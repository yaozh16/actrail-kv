<!-- 本文件定义采集存储抽象、后端职责和读取边界。 -->
# 采集存储架构

`actrail-kv-storage` 为 Receiver、Analyzer 和 Export 提供统一的采集存储接口。公共入口按配置选择后端，各后端自行初始化并管理维护任务。v0.2.6 起，两个后端默认启用[透明压缩](compression.md)，升级前请查看[兼容与回退](compression.md#兼容与回退)。

```mermaid
flowchart LR
    Receiver -->|append| CaptureStore
    Analyzer -->|scan| CaptureStore
    Export -->|scan| CaptureStore
    Config --> Factory[后端选择]
    Factory -->|open| SQLite[SQLite 后端]
    Factory -->|open| NDJSON[NDJSON 后端]
    SQLite -. 实现 .-> CaptureStore
    NDJSON -. 实现 .-> CaptureStore
```

## 接口与初始化

`CaptureStore` 提供异步 `append` 和带 `CaptureFilter` 的 `scan`。扫描范围在打开时固定，匹配记录逐条返回。Receiver 在追加完成后返回 202。

每个后端提供 `open(config, access)`，返回 `Arc<dyn CaptureStore>`。后端负责资源初始化和周期清理调度。公共入口只负责选择后端，未编译的后端在打开时返回错误。[构建说明](../../reference/sdk/index.md#编译后端选择)列出了后端编译选项。

Analyzer 的托管存储入口和历史文件入口共用语料校验与分析核心。历史文件采用原有宽松解析，记录物理行号，并将未知字段纳入请求 ID。

## SQLite 后端

SQLite 后端通过独立插件实现数据库操作，调用端负责插件加载和存储接口适配。进程中的连接使用同一份系统 SQLite 动态库，共享文件锁表和 WAL 共享内存状态。

插件通过 C ABI 接收 JSON 请求并返回类型化错误，分配方释放缓冲区。扫描通过同步回调逐条传递记录，在首次 SQLite step 后通知调用端快照就绪。调用端维持有界背压，并在消费者退出时取消扫描。引用计数使动态库保持加载，直到实例及扫描任务结束。

SQLite 使用 WAL 和只读扫描事务。每行保存完整记录与独立索引字段，索引为 `(session_key, captured_at)` 和 `(captured_at)`。索引时间键规范化为纳秒精度的 UTC 文本，完整记录保留原有时间表示。

保留期维护分批删除到期行。容量计数表通过触发器维护 `record` 列的 TEXT 与 BLOB 字节总量，旧数据库首次打开时回填计数。容量淘汰按 `(captured_at, id)` 顺序执行，与新记录写入处于同一个立即写事务。

## NDJSON 后端

托管 NDJSON 使用目录存储。分片名称编码 UTC 窗口、分片序号和唯一标识，默认窗口为一小时，默认大小上限为 64 MiB。单条记录超过分段大小上限时独占一个分片，但仍受总容量约束。

容量回收在写锁内按最旧分段执行。读者记录各分片在原始 NDJSON 中的已提交长度，并逐个读取固定范围。追加与快照边界确定由同一把短期跨进程锁协调。

分片所属时间窗口整个到期后可回收，新扫描直接排除已过期记录。已建立的扫描若遇到尚待读取的分片被回收，会返回快照失效错误。

## 容量与保留期

[存储配置](../../configuration.md#采集存储)通过 `storage.backend` 选择后端。共享设置默认保留 7 天，容量上限为 256 MiB。各后端可覆盖期限并设置独立的清理参数。只读实例按配置处理筛选和到期可见性，可写实例周期清理。

SQLite 按实际记录字节计量，NDJSON 按普通分片和压缩分片的文件总字节计量。可写实例打开时和写入前执行容量回收。关闭时间清理不会关闭容量约束。SQLite 的索引、空闲页和 WAL 不计入逻辑数据容量。
