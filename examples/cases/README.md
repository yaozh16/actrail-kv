<!-- 说明综合示例的运行方式及单份报告中的诊断证据。 -->
# 综合示例

本示例在同一份报告中展示结构缺陷、影响排名、前缀树、会话刷新与复用指标。

本目录提供**一份综合语料、一次分析、一份最终 HTML 报告**。35 条请求全部为合成业务内容，无需调用模型或连接线上服务。

[查看已生成的 Markdown 报告](report.md)。HTML 的缺陷详情使用 SVG 对照真实请求变体，显示变化内容和后续相同但被阻断的上下文。

## 生成报告

在本目录执行（需要 Rust/Cargo 和项目构建依赖）：

```bash
bash run.sh
```

脚本读取本目录的 `requests.ndjson`，使用 `settings.toml` 配置，生成 `analysis.json`、[HTML 报告](report.html)和 [Markdown 报告](report.md)。重复运行更新本目录的报告。

```text
requests.ndjson（35 条请求）
        │
        ▼
     Analyze ──→ analysis.json ──→ Report ──→ report.html
        │                                      │
        └─ 模板 / 缺陷 / 排名 / 会话 / 复用 ──────┘
```

输入为当前采集协议的 NDJSON，可直接替换为自己的采集记录。`agent_key` 区分请求类别；`session_key` 保留会话顺序。所有请求位于同一小时，使用默认比较时间窗与默认对齐预算。

## 在同一份报告中看什么

| 请求行 | 请求类别 / 会话 | 问题及报告证据 |
|---|---|---|
| 1–4 | `coding-time` | 不同日期的工作区信息更新时间位于工程规范之前：`content_variation`，展示变化区域 X 以及后面被阻断的稳定内容 P2 |
| 5–8 | `support-policy` | 两个客服实例交替使用 7 天和 15 天退货规则：`fixed_variants`，展示少数固定版本及对应稳定后缀 |
| 9–12 | `account-context` | 账户 JSON 值相同，键序和空白不同：`structured_data_equivalent`，展示模型可见字符串的表示差异 |
| 13–16 | `user-memory` | 用户记忆插在固定答复规范之前：`insertion_deletion` 与内容变化的混合证据 |
| 17–20 | `tool-router` | 相同的两个工具交换注册顺序：`reorder`，展示工具身份对应及其后稳定内容 |
| 21–27 | `incident-refresh` | 排障会话第 5 轮以摘要替换历史：一次上下文刷新、废弃前缀字节，以及上报缓存指标和时延 |
| 28–31 | `incident-append-only` | 正常追加的对照会话：零次刷新；提供按字节折算的 usage |
| 32–35 | `release-long-context` | 长规则和长操作手册之间插入审核日期，P1/P2 保留首尾、中间标注省略字节数 |

建议按下面的顺序阅读：

1. **结构复用率**：查看当前复用率、已知可恢复部分和潜在上界。
2. **Top K**：在同一张表里比较不同组件的问题，查看受影响请求数、被阻断的稳定字节和优先级。按问题链接进入详细证据。
3. **缺陷详情**：核对 `P1 → X → P2`。P1 展示该代表请求变化之前的完整上下文，X 是分歧区域，P2 是后续重新出现的稳定内容；有些问题直接发生在开头，P1 可以很短或为空。
4. **模板前缀树**：观察稳定节点、动态分支与各片段覆盖率，理解为什么看起来内容大体相同的请求会提前失去前缀复用。
5. **会话与缓存指标**：找到 `incident-refresh`，对照第 4、5 轮；再与 `incident-append-only` 比较。其他组件改写前部内容也可能产生刷新提示。

全部请求的 usage 按 UTF-8 每 4 字节折算 1 token，向上取整。输入统计消息和工具定义的紧凑 JSON，缓存量取同会话相邻输入的公共前缀，输出按固定示例答复折算。

缺陷按证据聚合。一个插入区域可以同时具有内容变化事实；同一组件也可能有多个被稳定片段隔开的变化区域。

## 维护语料

`generate.py` 以业务语句组织数据，生成 `requests.ndjson`。修改业务内容后运行：

```bash
python3 generate.py
cargo test --release -p actrail-kv-analyzer --test case_fixtures
bash run.sh
```

回归验证默认参数下的五类结构事实、正常与刷新会话、复用上界及指标来源。最终报告由当前 Reporter 生成。

概念说明：[上下文结构缺陷](../../docs/concepts/context_defect.md)、[结构复用率](../../docs/concepts/prefix_reuse.md)、[请求模板](../../docs/concepts/template.md)。
