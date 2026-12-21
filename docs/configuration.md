<!-- 本文件说明业务配置段和命令行参数的使用方式。 -->
# 配置参考

[采集存储](#采集存储) · [NDJSON 轮转](#ndjson-轮转与清理) · [Receiver](#receiver) · [Analyze](#analyze) · [Export](#export) · [Report](#report)

## 统一设置

各节的 JSON Field Table 使用从根开始的完整路径。配置文件使用 **TOML**。例如，`storage.backends.ndjson.segment_seconds` 对应 `[storage.backends.ndjson]` 表中的 `segment_seconds`。路径里的 `[]` 表示数组元素。

默认值表示字段省略时的行为。仅设置需要覆盖的字段即可。完整的嵌套对象和 Rust 类型见[配置布局](architecture/config-layout.md)。

Receiver、Analyzer、Export 和 Report 共用 `~/.actrail/actrail-kv/settings.toml`，也可以给任一命令传入 `--config <path>` 选择另一份设置。每个命令读取自己的段。Receiver、Analyzer 和 Export 默认共用顶层的 `storage` 段。

- 缺少文件或字段时，命令将本次所需的默认值写回，保留已有值和其他命令的段。无效 TOML 或正在使用的配置字段无效时会报错，并保留原文件。
- 显式 CLI 参数优先于设置文件，并只对当前调用生效。文件内的相对路径从设置文件目录解析，CLI 路径从当前目录解析。
- 默认采集目录与产物位于设置文件目录。Receiver 写入 `captures/`，Analyzer 生成 `analysis.json`，Export 生成 `exported.ndjson`，Report 生成 `report.html` 与 `report.md`。

例如，可以先写一份只包含需要调整的设置，其余字段由各命令补齐。

```toml
[receiver]
listen = "127.0.0.1:8080"

[storage]
backend = "ndjson"

[analyzer]
output = "analysis.json"

[analyzer.options]
top_k = 20

[analyzer.selection]
session_keys = []
time_ranges = []

[export]

[report]
locale = "zh-CN"
```

`--storage-config` 可指定包含 `[storage]` 的独立 TOML 文件，覆盖本次命令使用的存储设置。

## Receiver

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `receiver.listen` | `string` | `"127.0.0.1:8080"` | 否 | HTTP 监听地址，必须为有效套接字地址。默认只接受本机连接，可由 `--listen` 覆盖 |
| `receiver.max_payload_bytes` | `integer` | `8388608` | 否 | 单次请求体字节上限，须大于零，可由 `--max-payload-bytes` 覆盖 |
| `receiver.output` | `string` | 无 | 否 | 设置后使用单文件 NDJSON 输出，否则使用 storage，`--output` 可覆盖 |

`--output` 与 `--storage-config` 互斥。单文件模式由一个进程独占文件，Unix 权限为 `0600`，不执行托管分片轮转。

Receiver 接受 `POST /requests`，body 必须是完整 JSON object。`X-Actrail-Endpoint-Key` 必填，`X-Actrail-Agent-Key`、`X-Actrail-Model-Deployment-Key`、`X-Actrail-KV-Namespace` 和 `X-Actrail-Source` 可选。前三项 metadata 提供后参与 comparison group，source 只记录采集来源。

## Analyze

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `analyzer.input` | `string` | 无 | 否 | NDJSON 输入路径，省略时依次使用 receiver.output、共享 storage，`--input` 可覆盖 |
| `analyzer.output` | `string` | `"analysis.json"` | 否 | 分析结果 JSON 输出路径，可由 `--output` 覆盖 |
| `analyzer.selection.session_keys` | `array<string>` | `[]` | 否 | 精确匹配任意会话键，空列表匹配全部。重复值合并 |
| `analyzer.selection.time_ranges` | `array<table>` | `[]` | 否 | 多个区间取并集，空列表不按时间区间过滤，`--time-range` 或 `--from`、`--until` 可覆盖 |
| `analyzer.selection.time_ranges[].from` | `string` | 无 | 与 until 至少一个非空 | 包含的下界，接受 YYYY-MM-DD 或 RFC 3339，日期取 UTC 当日零点 |
| `analyzer.selection.time_ranges[].until` | `string` | 无 | 与 from 至少一个非空 | 不包含的上界，接受 YYYY-MM-DD 或 RFC 3339，日期取 UTC 当日零点 |
| `analyzer.selection.last_n` | `integer` | 无 | 否 | 按采集时间保留最新 N 条匹配记录，未指定时全部，指定值须大于零，`--last-n` 可覆盖 |

CLI 的 `--input` 与 `--storage-config` 互斥。`--session-key` 和 `--time-range` 可重复传入，各自覆盖对应的筛选列表。单个时间段也可以用 `--from`、`--until` 指定，与 `--time-range` 互斥。会话条件与时间条件取交集，再应用 `--last-n`。

下面的命令将指定会话 和时间段内最新的 100 条记录送入分析，再生成报告。筛选可用于 `--storage-config` 或 `--input`。

```bash
actrail-kv-analyze --config settings.toml \
  --session-key session-a --session-key session-b \
  --time-range 2026-11-20..2026-11-21 --time-range 2026-11-23..2026-11-25 \
  --last-n 100
actrail-kv-report --config settings.toml
```

将同一筛选条件保存到设置文件时，每个区间对应一个数组元素。起点必须早于终点。

```toml
[analyzer.selection]
session_keys = ["session-a", "session-b"]
last_n = 100

[[analyzer.selection.time_ranges]]
from = "2026-11-20"
until = "2026-11-21"

[[analyzer.selection.time_ranges]]
from = "2026-11-23"
until = "2026-11-25"
```

### 分析配置参数

算法阈值与资源上限存放于 `analyzer.options` 的子表中。各子表直接对应共享契约中的子模块配置，`stability` 由模板提取和缺陷诊断共用。每次分析的生效参数会写入 `analysis.json` 的 `run.options`。

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `analyzer.options.top_k` | `integer` | `20` | 否 | 排名输出条数，须大于零，可由 `--top-k` 覆盖 |
| `analyzer.options.corpus.max_record_bytes` | `integer` | `8388608` | 否 | 输入记录的字节上限，须大于零。超限跳过该请求 |
| `analyzer.options.corpus.max_records` | `integer` | `1000000` | 否 | 载入记录数量上限，须大于零。超限中止分析 |
| `analyzer.options.projection.comparison_window_seconds` | `integer` | `3600` | 否 | 比较时间窗的秒数，须大于零，可由 `--comparison-window-seconds` 覆盖 |
| `analyzer.options.projection.max_units` | `integer` | `512` | 否 | 每条请求的投影单元数量上限，须大于零。超限跳过该请求 |
| `analyzer.options.projection.max_text_unit_bytes` | `integer` | `1048576` | 否 | 单个文本投影单元的字节上限，须大于零。超限跳过该请求 |
| `analyzer.options.candidate.min_members` | `integer` | `3` | 否 | 抽取模板的最少请求数，至少为 2 |
| `analyzer.options.candidate.compatibility_threshold` | `float` | `0.68` | 否 | 模板兼容度阈值，范围 0 到 1 |
| `analyzer.options.candidate.max_dynamic_coverage_ratio` | `float` | `0.35` | 否 | 动态内容覆盖比例上限，范围 0 到 1 |
| `analyzer.options.candidate.max_candidates_per_request` | `integer` | `128` | 否 | 每条请求的候选数量上限，须大于零 |
| `analyzer.options.stability.stable_support_ratio` | `float` | `0.80` | 否 | 稳定片段支持率，范围 0 到 1 |
| `analyzer.options.stability.min_stable_support` | `integer` | `3` | 否 | 稳定片段最少支持记录数，至少为 2 |
| `analyzer.options.stability.min_anchor_bytes` | `integer` | `24` | 否 | 精确匹配锚点最少字节数，须大于零 |
| `analyzer.options.template.max_alignment_cells` | `integer` | `2000000` | 否 | 单次对齐单元格上限，须大于零。超限跳过本次对齐 |
| `analyzer.options.template.max_total_alignment_cells` | `integer` | `64000000` | 否 | 每组累计对齐单元格上限，须大于零。超限跳过该组 |
| `analyzer.options.diagnosis.fixed_variant_max` | `integer` | `3` | 否 | 固定版本数上限，须大于零。变体数还需少于成员数 |
| `analyzer.options.diagnosis.min_blocked_bytes` | `integer` | `64` | 否 | 纳入阻断分析的稳定内容最少字节数，须大于零 |
| `analyzer.options.prefix_view.max_nodes` | `integer` | `5000` | 否 | 模板前缀树视图的节点数量上限，0 关闭前缀树视图输出 |
| `analyzer.options.prefix_view.excerpt_bytes` | `integer` | `96` | 否 | 前缀树节点文本摘录上限，按字符计数，须大于零 |

坏行和无法识别的请求格式会在 `analysis.json` 中记录跳过原因。

提高对齐单元格上限时，单次 LCS 内存约为 cells × 8 字节，请按机器内存设置。

## 采集存储

Receiver、Analyzer 和 Export 共用以下设置。后端可以分别覆盖保留时间和总容量，省略的项逐项继承共享值。切换后端后重启 Receiver。可用后端取决于[编译选项](reference/sdk/index.md#编译后端选择)。

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `storage.backend` | `string` | `"ndjson"` 或仅启用 SQLite 时的 `"sqlite"` | 否 | 存储后端，可选 sqlite、ndjson |
| `storage.retention.max_age_seconds` | `integer` | `604800` | 否 | 共享保留时长，单位秒，默认 7 天，0 表示关闭过期清理，后端专属值优先 |
| `storage.retention.max_size_bytes` | `integer` | `268435456` | 否 | 默认 256 MiB，须大于零，容量超限淘汰最旧数据。SQLite 按 TEXT 和 BLOB 的实际字节计量，NDJSON 按托管分片字节计量 |

v0.2.6 默认启用[透明压缩](architecture/storage/compression.md)。共享存储的读写程序和 SQLite 插件需要一起升级。单文件输入输出和导出仍使用标准 NDJSON。

### NDJSON 轮转与清理

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `storage.backends.ndjson.directory` | `string` | `"captures"` | 否 | 分片目录，相对路径以所属配置文件目录为基准，须非空 |
| `storage.backends.ndjson.segment_seconds` | `integer` | `3600` | 否 | 每个时间分片的秒数，须大于零 |
| `storage.backends.ndjson.max_segment_bytes` | `integer` | `67108864` | 否 | 活跃分片压缩前的字节上限，须大于零 |
| `storage.backends.ndjson.retention.max_age_seconds` | `integer` | 继承 `storage.retention.max_age_seconds` | 否 | 保留秒数，0 关闭过期清理 |
| `storage.backends.ndjson.retention.max_size_bytes` | `integer` | 继承 `storage.retention.max_size_bytes` | 否 | 容量上限（字节），须大于零 |
| `storage.backends.ndjson.retention.cleanup_interval_seconds` | `integer` | `60` | 否 | 封口分片压缩检查与过期清理的周期，单位秒，须大于零 |
| `storage.backends.ndjson.retention.max_segments_per_cleanup` | `integer` | 不限 | 否 | 按时间清理时单次最多回收的分片数，容量清理不受此限制，指定值须大于零 |

**新建文件取决于采集时间和文件大小。** `session_key` 不参与分片。多个会话可以共用文件，同一会话也可以跨文件。

1. 写入时按记录的 `captured_at` 选择 UTC 窗口。窗口从 Unix 纪元起按固定秒数划分，包含起点、排除终点。窗口内首次写入才创建文件。
2. 若该窗口的最后一个分片已压缩，则新建分片。否则优先追加到最后一个普通分片。追加完整一行后将超过大小上限时才新建分片。单行超过分片上限时独占一个文件。
3. 写入前若总容量不足，按从旧到新的顺序删除整片。单条记录超过总容量时拒绝写入并保留已有数据。

活跃分片使用 `.ndjson`。写入端在后台将封口分片压缩为 `.ndjson.zst`，读取端自动解压。普通分片和压缩分片均按当前文件大小计入总容量。磁盘还需为压缩期间的临时文件留出空间。

记录过期后，新查询立即排除该记录，写入端也拒绝过期记录。按时间清理时，整个窗口到期后才删除文件。关闭时间清理仍保留容量限制。

### SQLite

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `storage.backends.sqlite.path` | `string` | `"captures.sqlite"` | 否 | 数据库文件位置，相对路径以所属配置文件目录为基准，须非空 |
| `storage.backends.sqlite.retention.max_age_seconds` | `integer` | 继承 `storage.retention.max_age_seconds` | 否 | 保留秒数，0 关闭过期清理 |
| `storage.backends.sqlite.retention.max_size_bytes` | `integer` | 继承 `storage.retention.max_size_bytes` | 否 | 容量上限（字节），须大于零 |
| `storage.backends.sqlite.retention.cleanup_interval_seconds` | `integer` | `60` | 否 | 启用保留期时的清理间隔，单位秒，须大于零 |
| `storage.backends.sqlite.retention.delete_batch_size` | `integer` | `256` | 否 | 单批删除记录数，须大于零 |

SQLite 按每条记录实际保存的文本或压缩字节数计算容量，不含索引、空闲页和 WAL。容量不足时淘汰最旧的记录。使用前参见[插件部署](reference/sdk/index.md#插件部署)。

### 存储配置示例

以下示例选择 NDJSON，继承共享保留时间。切换到 SQLite 后，保留时间由该后端覆盖。

```toml
[storage]
backend = "ndjson"

[storage.retention]
max_age_seconds = 604800
max_size_bytes = 268435456

[storage.backends]

[storage.backends.sqlite]
path = "captures.sqlite"

[storage.backends.sqlite.retention]
max_age_seconds = 1209600
delete_batch_size = 256

[storage.backends.ndjson]
directory = "captures"
segment_seconds = 3600
max_segment_bytes = 67108864

[storage.backends.ndjson.retention]
cleanup_interval_seconds = 60
max_segments_per_cleanup = 128
```

## Export

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `export.output` | `string` | `"exported.ndjson"` | 否 | NDJSON 输出位置，可由 `--output` 覆盖 |
| `export.session_key` | `string` | 无 | 否 | 精确匹配的单个会话键，未指定时匹配全部，`--session-key` 可覆盖 |
| `export.from` | `string` | 无 | 否 | 包含的下界，接受 YYYY-MM-DD 或 RFC 3339，日期取 UTC 当日零点，可由 `--from` 覆盖 |
| `export.until` | `string` | 无 | 否 | 不包含的上界，接受 YYYY-MM-DD 或 RFC 3339，日期取 UTC 当日零点，可由 `--until` 覆盖 |

同时指定时间上下界时，起点须早于终点。

```bash
actrail-kv-export --config settings.toml \
  --session-key session-a --from 2026-11-23 --until 2026-11-24
```

`export` 段支持 `output`、`session_key`、`from`、`until`。默认从共享存储导出全部记录到配置目录的 `exported.ndjson`。导出的标准 NDJSON 可交给 Analyzer 的 `--input`。可显式传 `--storage-config` 覆盖导出的存储。

## Report

| JSON Field Path | 类型 | 默认值 | 必填 | 说明与约束 |
|---|---|---|---|---|
| `report.input` | `string` | 无 | 否 | 省略时使用 analyzer.output，仍未指定时使用设置目录下 analysis.json，`--input` 可覆盖 |
| `report.output` | `string` | 无 | 否 | 省略时 Markdown 单格式使用 report.md，其余使用 report.html，双格式输出使用同一文件名主体，`--output` 可覆盖 |
| `report.format` | `string` | 无 | 否 | 可选 html、md，未指定时同时生成 HTML 和 Markdown，`--format` 可覆盖 |
| `report.locale` | `string` | `"zh-CN"` | 否 | 支持 zh-CN、en-US，也接受 zh、en、大小写与下划线变体，`--locale` 可覆盖 |

默认双份模式下，`report.html`、`report.md` 或无后缀的 `report` 都会派生为
`report.html` + `report.md`。指定单一格式时，显式输出路径原样使用，默认生成 `report.html` 或 `report.md`。

HTML 证据经过 HTML 转义，Markdown 使用 GFM 语法，缺陷详情包含[内嵌 SVG 对比图](reference/report/output.md)。
locale 只影响报告固定文案、表头和说明，请求原文、技术标识及 analyzer insights 保持原样。

报告首屏的 90% 结构复用率目标是报告层的产品参数，写死在 `actrail-kv-report` 中，不作为配置项提供，调整目标只需改报告代码，不需要重新分析。

## 当前适配范围

分析器只支持 OpenAI-compatible chat payload：字符串 `model`、数组 `messages` 和可选 `tools`。不同 comparison group 绝不互相聚类。没有 tokenizer、模型 chat template 或真实 KV 命中数据时，`blocked_stable_bytes` 是可观察请求结构的代理指标，而不是 Token、KV miss 或金额收益。

## 生成示例配置

示例文件由业务配置的默认值生成，字段注释来自 Rust 文档注释。修改配置类型后，在仓库根目录重新生成：

```bash
cargo run -q -p actrail-kv-analyze --example generate_config \
  > examples/analyze.config.example.toml
cargo run -q -p actrail-kv-receiver-bin --example generate_config \
  > examples/receiver.config.example.toml
```

## 未知配置字段

配置中出现当前版本不认识的字段时，命令输出包含字段路径的 warning，并继续读取已知字段。检查范围仅限本次读取的业务配置段。补齐默认值时，已有字段和注释会保留，包括未知字段。字段类型错误或 TOML 语法错误仍会导致加载失败。

## 查询命令版本

Receiver、Analyze、Report、Export 均支持 `--version` 和 `-V`。版本号直接来自根 `Cargo.toml` 的 `[workspace.package].version`，各命令通过 `version.workspace = true` 继承。
