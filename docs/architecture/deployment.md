# 部署架构

[整体架构](index.md)中的采集、分析和报告组件可通过命令行或 SDK 使用。两种方式共用[采集服务](receiver/index.md)和[存储接口](storage/index.md)，区别在于调用方式和分析结果的交接方式。

## 命令行与文件

```mermaid
flowchart TB
    Gateway[应用或网关] -->|POST /requests| Receiver[actrail-kv-receiver]
    Receiver --> Store[(SQLite 或分片 NDJSON)]
    Store --> Analyze[actrail-kv-analyze]
    File[已有 NDJSON 文件] -->|--input| Analyze
    Store --> Export[actrail-kv-export] --> Snapshot[导出的 NDJSON 文件]
    Analyze --> JSON[analysis.json] --> Report[actrail-kv-report]
    Report --> HTML[report.html]
    Report --> MD[report.md]
```

- **本地分析**可以从[已有 NDJSON 文件](../reference/analyze/input.md)开始，依次运行分析和报告命令。完整命令见[快速开始](../../README.md#快速开始)。
- **持续采集**时，应用通过 [HTTP 接口](../reference/receiver/input.md) 上报请求。接收、分析和导出命令指向同一份存储。接收服务可以常驻，分析和导出按需运行。部署步骤见[部署指南](../deployment/fullchain-deployment-guide.md)。

报告命令读取分析结果，默认同时生成两种[报告文件](../reference/report/output.md)。需要单独提取采集记录时，可单独运行导出命令。

## 原生 SDK 与内存交接

```mermaid
sequenceDiagram
    participant H as 宿主程序
    participant R as Receiver
    participant S as 采集存储
    participant A as Analyzer
    participant P as Reporter
    loop 持续采集
        H->>R: 提交请求
        R->>S: 持久化采集记录
        R-->>H: 采集回执
    end
    H->>A: 按筛选条件分析
    A->>S: 查询采集记录
    S-->>A: 返回记录
    A-->>H: AnalysisOutput
    H->>P: 传入 AnalysisOutput
    P-->>H: ReportOutput
```

宿主程序通过[原生动态库或 Rust SDK](sdk/index.md) 提交请求。采集记录持久化到存储中，分析结果和报告保留在内存中。需要文件时，宿主程序可以[显式导出](sdk/index.md#内存产物交接)。
