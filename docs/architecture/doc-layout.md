```text
README.md # 项目介绍与使用入口
examples/cases/README.md # 综合示例导览
examples/cases/report.md # 示例诊断报告
docs/ # 项目文档
├── assets/ # 文档配图
│   ├── readme/prefix-example.svg # 首页示例图
│   └── architecture/ # 架构配图
│       ├── prefix-order.svg # 前缀复用原理图
│       └── diagnostic-architecture.svg # 诊断架构图
├── configuration.md # 配置参考
├── deployment/ # 部署指南
│   └── fullchain-deployment-guide.md # 服务部署与验证
├── concepts/ # 核心概念
│   ├── template.md [x] # 请求模板
│   ├── context_defect.md # 结构缺陷与修复
│   └── prefix_reuse.md # 结构复用率与优化空间
├── reference/ # 接口参考
│   ├── index.md # 命令索引
│   ├── sdk/ [x] # SDK 使用指南
│   │   └── index.md [x] # SDK 接入与升级
│   ├── receiver/ # 请求采集协议
│   ├── analyze/ # 分析输入与输出
│   └── report/ # 报告输入与输出
├── integration/ # 应用接入
│   └── <provider>/ # 供给方接入指南
└── architecture/ # 系统设计
    ├── code-layout.md # 源码导航
    ├── config-layout.md [x] # 配置结构与约束
    ├── deployment.md # 部署架构
    ├── doc-layout.md # 文档导航
    ├── index.md # 设计原理与整体架构
    ├── constraints.md # 运行与数据处理约束
    ├── sdk/ [x] # SDK 设计
    │   ├── index.md [x] # SDK 架构
    │   └── abi.md [x] # C ABI 与兼容性
    ├── receiver/ [x] # 采集模块
    │   └── index.md [x] # 采集服务设计
    ├── storage/ # 存储模块
    │   ├── index.md # 存储接口与后端
    │   └── compression.md [x] # 存储压缩与版本升级
    └── analyze/ # 分析模块
        └── pipeline.md # 分析流水线
```

状态：`[ ]` 待开始，`[/]` 修改中，`[x]` 完成，`[-]` 待删除或待迁移走。无标记节点沿用已有文档。
