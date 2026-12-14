<!-- 帮助 LLM 应用开发者理解前缀复用问题、运行示例并接入自己的请求。 -->
<div align="center">

# actrail-kv

**面向 LLM 应用与 AI Agent 的 KV Cache 优化诊断工具**

[![版本 0.2.5](https://img.shields.io/badge/version-0.2.5-2563eb)](Cargo.toml)
[![Rust 2021](https://img.shields.io/badge/Rust-2021-b7410e)](Cargo.toml)
[![许可 MulanPSL-2.0](https://img.shields.io/badge/license-MulanPSL--2.0-16845b)](LICENSE)

actrail-kv 对比多条 LLM 请求，定位打断前缀复用的提示词、消息和工具定义，并按潜在影响给出优化建议。

[核心能力](#核心能力) · [快速开始](#快速开始) · [接入自己的应用](#接入自己的应用) · [文档导航](#文档导航)

</div>

---

## 提示词顺序与前缀复用

前缀缓存从请求开头连续匹配。变化越早出现，能复用的公共前缀就越短。

客服助手把退货期限写在操作指引之前。当期限从「十五天」变为「七天」时，前缀匹配就在期限处中断。后续 **289 字节**的固定内容随之失去复用机会。

[![退货期限分为十五天和七天两种，后续相同的订单核对与退款指令被阻断](docs/assets/readme/support-policy.svg)](docs/assets/readme/support-policy.svg)

### 如何调整

- **规则版本不一致**时，统一退货规则的配置来源。
- **两种期限都适用**时，可在保持语义的前提下，把共用的操作指引移到退货期限之前。

## 核心能力

- **定位内容差异**，找出过早出现的动态值、模板版本差异和等价 JSON 的不同写法。
- **检查排列顺序**，识别插在固定指令之间的消息和注册顺序变化的工具。
- **确定修复优先级**，从排名靠前的问题查看代表请求和调整建议。
- **追踪会话变化**，找到历史上下文被替换的轮次。
- **评估优化空间**，比较当前结构复用率与修复已知问题后的估算上界。

## 工作原理

### 如何发现问题

1. **识别共同模板**。按逻辑入口、模型等条件对请求分组，从每组中归纳重复出现的结构。
2. **定位复用中断点**。对比同一模板下的请求，找出差异之后再次出现的相同内容。
3. **合并重复问题**。汇总多条请求中同一位置的差异，保留代表请求供排查。

### 如何解读报告指标

| 指标 | 回答的问题 | 计算依据 |
|---|---|---|
| [排序分数](docs/reference/analyze/output.md#排序契约) | 哪个问题值得先查？ | 被阻断的稳定字节数 × 受影响请求数 × 置信度 |
| [结构复用率](docs/concepts/prefix_reuse.md) | 同一会话中，多少上下文与上一轮共享前缀？ | 相邻请求的公共前缀字节总数 ÷ 各对中后一条请求的上下文字节总数 |
| [实际缓存命中率](docs/reference/receiver/input.md) | 模型服务实际复用了多少输入？ | 上游用量数据中的缓存命中 token 数 ÷ 输入 token 总数 |

## 快速开始

### 生成本地报告

示例从本地文件读取请求，将报告写入临时目录，无需模型 API Key。

安装 Rust 和 Cargo 后，在仓库根目录用 Bash 执行以下命令。

```bash
cargo build --release -p actrail-kv-analyze -p actrail-kv-report

demo_output="$(mktemp -d)"
target/release/actrail-kv-analyze \
  --config "$demo_output/settings.toml" \
  --input examples/quickstart/requests.ndjson
target/release/actrail-kv-report --config "$demo_output/settings.toml"

echo "$demo_output/report.html"
echo "$demo_output/report.md"
```

### 核对示例结果

用浏览器打开输出的 `report.html`，在 Top K 中选择第一项，或直接阅读 `report.md`。

| 检查项 | 预期结果 |
|---|---|
| 分析摘要 | 4 条请求，1 个问题 |
| 差异位置 | 系统消息中的 Workspace 名称 |
| 被阻断的稳定内容 | 67 字节 |
| 受影响请求 | 3 条 |

[查看 35 条合成请求的综合报告](examples/cases/report.md)

## 接入自己的应用

### 请求格式

当前支持 OpenAI-compatible Chat 请求，必填字段为字符串 `model` 和数组 `messages`，可选字段包括 `tools`。

### 接入方式

| 你的场景 | 从哪里开始 |
|---|---|
| 已有请求日志 | 按[分析输入格式](docs/reference/analyze/input.md)整理为 NDJSON，用上面的 `--input` 指定文件 |
| 持续采集网关或应用请求 | [部署 Receiver](docs/deployment/fullchain-deployment-guide.md)，通过 HTTP 上报完整请求 |
| 在宿主程序中调用 | [使用原生动态库或 Rust SDK](docs/reference/sdk/index.md) |

### 数据保护

完整请求和报告可能包含客户代码、对话及工具参数。请限制访问，并按业务要求设置[采集记录保留期限](docs/configuration.md#采集存储)。

## 文档导航

| 想了解什么 | 阅读入口 |
|---|---|
| 哪些差异值得修复 | [请求模板](docs/concepts/template.md) · [结构缺陷与修复策略](docs/concepts/context_defect.md) |
| 如何解释复用率和优化上界 | [前缀复用](docs/concepts/prefix_reuse.md) |
| 如何设置存储、筛选范围和报告格式 | [配置参考](docs/configuration.md) |
| 如何查询命令和数据格式 | [接口索引](docs/reference/index.md) · [分析结果与评分](docs/reference/analyze/output.md) · [报告输出](docs/reference/report/output.md) |

## 许可

[木兰宽松许可证，第 2 版（MulanPSL-2.0）](LICENSE)
