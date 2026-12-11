# LLM KV 缓存结构诊断

输入 35 条，分析 35 条，跳过 0 条；发现 6 个上下文结构缺陷。

## 结构复用率

结构复用率 = 会话内相邻请求对的公共前缀字节合计 / 每对后一条请求的上下文字节合计。

| 指标 | 数值 |
|---|---:|
| 当前 | 31.0% |
| 目标 | 90% |
| 补完已知结构问题后的上界 | 76.7% |
| 已知可恢复 | 6.7 KB |

### 字节构成

| 构成 | 字节 |
|---|---:|
| 已复用 | 5 KB |
| 已知可恢复 | 7 KB |
| 每轮新增 | 3 KB |

> 会话首个请求没有前序，不进入相邻请求对统计。

距目标 59.0 个百分点。修复已知结构问题后的上界为 76.7%，仍差 13.3 个百分点。覆盖 8 个会话的 27 个相邻请求对。

### 结构代理 vs 真实命中

结构复用率按字节计算：公共前缀 / 上下文。真实命中率按 token 计算：上游 usage 的 cached 合计 / prompt 合计。

| 会话 | 结构复用率（字节） | 真实命中率（token） | 差值 | 口径覆盖 |
|---|---:|---:|---:|---|
| `release-long-context` | 51.2% | 38.3% | +12.9pp | 真实 4 / 估算 0 |
| `incident-append-only` | 65.3% | 59.8% | +5.5pp | 真实 4 / 估算 0 |
| `coding-time` | 20.3% | 15.9% | +4.4pp | 真实 4 / 估算 0 |
| `support-policy` | 15.4% | 12.4% | +3.0pp | 真实 4 / 估算 0 |
| `user-memory` | 18.8% | 17.1% | +1.7pp | 真实 4 / 估算 0 |
| `incident-refresh` | 61.9% | 60.2% | +1.6pp | 真实 7 / 估算 0 |
| `tool-router` | 4.6% | 3.2% | +1.3pp | 真实 4 / 估算 0 |
| `account-context` | 5.4% | 5.4% | +0.0pp | 真实 4 / 估算 0 |

## Top K

| 排名 | 位置 | 被阻断稳定字节 | 受影响请求 | 得分 | 建议动作 | 缺陷 |
|---:|---|---:|---:|---:|---|---|
| 1 | `$.messages[0].content (role=system) · 单元 #2` | 652 | 3 | 1956.00 | 评估将易变内容后移到稳定上下文之后 | [动态内容导致前缀复用中断 · release-long-context · $.messages\[0\].content](#缺陷-defect-bdaacbcedef116ed4513913c) |
| 2 | `$.messages[0].content (role=system) · 单元 #2` | 355 | 3 | 1042.27 | 评估将易变内容后移到稳定上下文之后 | [动态内容导致前缀复用中断 · coding-time · $.messages\[0\].content](#缺陷-defect-811e48fb99579b1cbd554e2f) |
| 3 | `$.messages[1].content (role=system) · 单元 #4` | 354 | 3 | 883.88 | 评估将中途变化改为尾部追加 | [动态内容插入或缺失 · user-memory · $.messages\[1\].content](#缺陷-defect-cf6303933ddedcf2d14d875a) |
| 4 | `$.messages[0].content (role=system) · 单元 #2` | 273 | 3 | 803.18 | 使用确定的模型可见序列化格式 | [等价 JSON 序列化不一致 · account-context · $.messages\[0\].content](#缺陷-defect-4943324756b0dee1af960586) |
| 5 | `$.tools[0] · 单元 #1` | 377 | 2 | 754.00 | 使用稳定且确定的元素生成顺序 | [上下文块顺序漂移 · tool-router · $.tools\[0\]](#缺陷-defect-3b54ae102998810e37c34444) |
| 6 | `$.messages[0].content (role=system) · 单元 #2` | 289 | 2 | 571.72 | 统一稳定内容的配置或模板版本 | [固定内容版本不一致 · support-policy · $.messages\[0\].content](#缺陷-defect-3e38ec50184178a3e814dfc3) |

## 缺陷详情

<a id="缺陷-defect-bdaacbcedef116ed4513913c"></a>

### 动态内容导致前缀复用中断 · release-long-context · $.messages\[0\].content

[↑ 返回 Top K](#top-k)

- 比较组: window=`1796115600` endpoint=`demo-gateway/chat/completions` model=`demo-model` schema=`openai-compatible-chat/v1`
- Agent: `release-long-context`
- KV namespace: `synthetic-demo`
- P1 公共前缀 754 bytes → X 同一位置内容不同 → P2 恢复稳定 652 bytes（支持 4 条）

#### 真实请求上下文对比

<svg xmlns="http://www.w3.org/2000/svg" font-family="system-ui,sans-serif" font-size="15" fill="#17202a" role="img" aria-labelledby="chart-title-defect-bdaacbcedef116ed4513913c chart-desc-defect-bdaacbcedef116ed4513913c" viewBox="0 0 1360 986" width="1360" height="986">
<title id="chart-title-defect-bdaacbcedef116ed4513913c">真实请求上下文对比</title>
<desc id="chart-desc-defect-bdaacbcedef116ed4513913c">从上到下：前部上下文 → 各请求的变化内容 → 后续相同上下文。</desc>
<defs><marker id="arrow-defect-bdaacbcedef116ed4513913c" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10Z" fill="#687786" /></marker></defs>
<path d="M680 354 C680 394 170 394 170 434" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" /><path d="M170 552 C170 592 680 592 680 632" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" /><path d="M680 354 C680 394 500 394 500 434" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" /><path d="M500 552 C500 592 680 592 680 632" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" /><path d="M680 354 C680 394 830 394 830 434" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" /><path d="M830 552 C830 592 680 592 680 632" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" /><path d="M680 354 C680 394 1160 394 1160 434" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" /><path d="M1160 552 C1160 592 680 592 680 632" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-bdaacbcedef116ed4513913c)" />
<g transform="translate(530 20)">
  <rect width="300" height="334" rx="8" fill="#e7f1fa" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P1 · 前部上下文</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">你是生产发布审核助手，依据以下团队规</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">则审查变更。</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">变更必须关联需求编号、负责人、影响服</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">务和预计发布窗口。</text>
    <rect x="0" y="160" width="274" height="21" rx="4" fill="#f3f4f6" stroke="#8793a0" stroke-dasharray="4 3" />
    <text x="8" y="175" font-size="13" font-family="monospace" xml:space="preserve">（省略 431 字节）</text>
    <text x="0" y="199" font-size="13" font-family="monospace" xml:space="preserve">单，便于复盘。</text>
    <text x="0" y="223" font-size="13" font-family="monospace" xml:space="preserve">审核结论应区分已验证事项和待处理事项</text>
    <text x="0" y="247" font-size="13" font-family="monospace" xml:space="preserve">，并指明负责人。</text>
    <text x="0" y="271" font-size="13" font-family="monospace" xml:space="preserve">团队规则结束。</text>
    <text x="0" y="295" font-size="13" font-family="monospace" xml:space="preserve">本次审核日期：2026</text>
  </g>
</g>
<g transform="translate(20 434)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X1</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">-09-23</text>
  </g>
</g>
<g transform="translate(350 434)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X2</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">-12-01</text>
  </g>
</g>
<g transform="translate(680 434)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X3</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">-11-19</text>
  </g>
</g>
<g transform="translate(1010 434)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X4</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">-10-08</text>
  </g>
</g>
<g transform="translate(530 632)">
  <rect width="300" height="334" rx="8" fill="#fff6df" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P2 · 相同但被阻断</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve"></text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">发布操作手册：</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">第一步：检查构建产物、版本号与审批记</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">录是否一致。</text>
    <rect x="0" y="160" width="274" height="21" rx="4" fill="#f3f4f6" stroke="#8793a0" stroke-dasharray="4 3" />
    <text x="8" y="175" font-size="13" font-family="monospace" xml:space="preserve">（省略 383 字节）</text>
    <text x="0" y="199" font-size="13" font-family="monospace" xml:space="preserve">第七步：记录最终版本、部署范围和遗留</text>
    <text x="0" y="223" font-size="13" font-family="monospace" xml:space="preserve">问题处理计划。</text>
    <text x="0" y="247" font-size="13" font-family="monospace" xml:space="preserve">第八步：通知值班人员接手观察，并归档</text>
    <text x="0" y="271" font-size="13" font-family="monospace" xml:space="preserve">本次发布记录。</text>
    <text x="0" y="295" font-size="13" font-family="monospace" xml:space="preserve">操作手册结束。</text>
  </g>
</g>
</svg>

#### X 变体

- 1 条请求; 代表请求: #1; 6 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`-09-23`

- 1 条请求; 代表请求: #2; 6 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`-12-01`

- 1 条请求; 代表请求: #3; 6 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`-11-19`

- 1 条请求; 代表请求: #4; 6 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`-10-08`

#### 已确认事实

- 内容持续变化: 观察到 4 个内容变体
- 模型可见层级范围: messages:VisibleText:message:system:content:system:-

#### 优化启示

- **评估将易变内容后移到稳定上下文之后**: 同一逻辑位置的变化过早阻断了后续稳定前缀

<a id="缺陷-defect-811e48fb99579b1cbd554e2f"></a>

### 动态内容导致前缀复用中断 · coding-time · $.messages\[0\].content

[↑ 返回 Top K](#top-k)

- 比较组: window=`1796115600` endpoint=`demo-gateway/chat/completions` model=`demo-model` schema=`openai-compatible-chat/v1`
- Agent: `coding-time`
- KV namespace: `synthetic-demo`
- P1 公共前缀 104 bytes → X 同一位置内容不同 → P2 恢复稳定 355 bytes（支持 4 条）

#### 真实请求上下文对比

<svg xmlns="http://www.w3.org/2000/svg" font-family="system-ui,sans-serif" font-size="15" fill="#17202a" role="img" aria-labelledby="chart-title-defect-811e48fb99579b1cbd554e2f chart-desc-defect-811e48fb99579b1cbd554e2f" viewBox="0 0 1360 746" width="1360" height="746">
<title id="chart-title-defect-811e48fb99579b1cbd554e2f">真实请求上下文对比</title>
<desc id="chart-desc-defect-811e48fb99579b1cbd554e2f">从上到下：前部上下文 → 各请求的变化内容 → 后续相同上下文。</desc>
<defs><marker id="arrow-defect-811e48fb99579b1cbd554e2f" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10Z" fill="#687786" /></marker></defs>
<path d="M680 162 C680 202 170 202 170 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" /><path d="M170 360 C170 400 680 400 680 440" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" /><path d="M680 162 C680 202 500 202 500 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" /><path d="M500 360 C500 400 680 400 680 440" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" /><path d="M680 162 C680 202 830 202 830 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" /><path d="M830 360 C830 400 680 400 680 440" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" /><path d="M680 162 C680 202 1160 202 1160 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" /><path d="M1160 360 C1160 400 680 400 680 440" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-811e48fb99579b1cbd554e2f)" />
<g transform="translate(530 20)">
  <rect width="300" height="142" rx="8" fill="#e7f1fa" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P1 · 前部上下文</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">你是研发助手，负责维护订单服务。</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">工作区信息更新时间：2026-</text>
  </g>
</g>
<g transform="translate(20 242)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X1</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">11-29 10:12</text>
  </g>
</g>
<g transform="translate(350 242)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X2</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">12-01 08:41</text>
  </g>
</g>
<g transform="translate(680 242)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X3</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">11-30 18:26</text>
  </g>
</g>
<g transform="translate(1010 242)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X4</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">11-27 16:05</text>
  </g>
</g>
<g transform="translate(530 440)">
  <rect width="300" height="286" rx="8" fill="#fff6df" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P2 · 相同但被阻断</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">。</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">先阅读仓库入口、接口契约与现有测试，</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">再定位问题涉及的模块。保持公开接口兼</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">容，复用项目已有组件，避免引入无关依</text>
    <text x="0" y="175" font-size="13" font-family="monospace" xml:space="preserve">赖。修改后运行对应的功能测试，解释行</text>
    <text x="0" y="199" font-size="13" font-family="monospace" xml:space="preserve">为变化以及尚未验证的边界。交付说明必</text>
    <text x="0" y="223" font-size="13" font-family="monospace" xml:space="preserve">须列出修改位置、验证结果与回滚方式，</text>
    <text x="0" y="247" font-size="13" font-family="monospace" xml:space="preserve">不得编造执行结果。</text>
  </g>
</g>
</svg>

#### X 变体

- 1 条请求; 代表请求: #1; 11 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`11-29 10:12`

- 1 条请求; 代表请求: #2; 11 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`12-01 08:41`

- 1 条请求; 代表请求: #3; 11 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`11-30 18:26`

- 1 条请求; 代表请求: #4; 11 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`11-27 16:05`

#### 已确认事实

- 内容持续变化: 观察到 4 个内容变体
- 模型可见层级范围: messages:VisibleText:message:system:content:system:-

#### 优化启示

- **评估将易变内容后移到稳定上下文之后**: 同一逻辑位置的变化过早阻断了后续稳定前缀

<a id="缺陷-defect-cf6303933ddedcf2d14d875a"></a>

### 动态内容插入或缺失 · user-memory · $.messages\[1\].content

[↑ 返回 Top K](#top-k)

- 比较组: window=`1796115600` endpoint=`demo-gateway/chat/completions` model=`demo-model` schema=`openai-compatible-chat/v1`
- Agent: `user-memory`
- KV namespace: `synthetic-demo`
- P1 公共前缀 89 bytes → X 混合变体 → P2 恢复稳定 354 bytes（支持 4 条）

#### 真实请求上下文对比

<svg xmlns="http://www.w3.org/2000/svg" font-family="system-ui,sans-serif" font-size="15" fill="#17202a" role="img" aria-labelledby="chart-title-defect-cf6303933ddedcf2d14d875a chart-desc-defect-cf6303933ddedcf2d14d875a" viewBox="0 0 1360 746" width="1360" height="746">
<title id="chart-title-defect-cf6303933ddedcf2d14d875a">真实请求上下文对比</title>
<desc id="chart-desc-defect-cf6303933ddedcf2d14d875a">从上到下：前部上下文 → 各请求的变化内容 → 后续相同上下文。</desc>
<defs><marker id="arrow-defect-cf6303933ddedcf2d14d875a" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10Z" fill="#687786" /></marker></defs>
<path d="M680 162 C680 202 170 202 170 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" /><path d="M170 384 C170 424 680 424 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" /><path d="M680 162 C680 202 500 202 500 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" /><path d="M500 384 C500 424 680 424 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" /><path d="M680 162 C680 202 830 202 830 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" /><path d="M830 384 C830 424 680 424 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" /><path d="M680 162 C680 202 1160 202 1160 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" /><path d="M1160 336 C1160 400 680 400 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-cf6303933ddedcf2d14d875a)" />
<g transform="translate(530 20)">
  <rect width="300" height="142" rx="8" fill="#e7f1fa" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P1 · 前部上下文</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">你是团队研发助手，协助维护订单服务与</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">发布流程。</text>
  </g>
</g>
<g transform="translate(20 242)">
  <rect width="300" height="142" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X1</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">&#60;memory&#62;用户记忆：工作区使用中文文档</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">，示例命令使用 Bash。&#60;/memory&#62;</text>
  </g>
</g>
<g transform="translate(350 242)">
  <rect width="300" height="142" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X2</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">&#60;memory&#62;用户记忆：维护订单服务，发布</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">前需要值班负责人审批。&#60;/memory&#62;</text>
  </g>
</g>
<g transform="translate(680 242)">
  <rect width="300" height="142" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X3</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">&#60;memory&#62;用户记忆：偏好先给结论，再列</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">出操作步骤。&#60;/memory&#62;</text>
  </g>
</g>
<g transform="translate(1010 242)">
  <rect width="300" height="94" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X4</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
  </g>
</g>
<g transform="translate(530 464)">
  <rect width="300" height="262" rx="8" fill="#fff6df" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P2 · 相同但被阻断</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">回答内部文档问题时，每个结论应注明文</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">档标题与章节。只使用当前用户有权限访</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">问的材料，不把推断当作已确认事实。多</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">个来源互相矛盾时分别陈述依据；没有足</text>
    <text x="0" y="175" font-size="13" font-family="monospace" xml:space="preserve">够证据时说明缺失的信息。输出按结论、</text>
    <text x="0" y="199" font-size="13" font-family="monospace" xml:space="preserve">依据、待确认事项排列，保留原文中的版</text>
    <text x="0" y="223" font-size="13" font-family="monospace" xml:space="preserve">本号与适用条件。</text>
  </g>
</g>
</svg>

#### X 变体

- 1 条请求; 代表请求: #1; 94 bytes
  - 位置: `$.messages[1].content`;`$.messages[1].role`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`<memory>用户记忆：工作区使用中文文档，示例命令使用 Bash。</memory>`

- 1 条请求; 代表请求: #2; 98 bytes
  - 位置: `$.messages[1].content`;`$.messages[1].role`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`<memory>用户记忆：维护订单服务，发布前需要值班负责人审批。</memory>`

- 1 条请求; 代表请求: #3; 83 bytes
  - 位置: `$.messages[1].content`;`$.messages[1].role`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`<memory>用户记忆：偏好先给结论，再列出操作步骤。</memory>`

- 1 条请求; 代表请求: #4; 0 bytes
#### 已确认事实

- 内容持续变化: 观察到 3 个内容变体
- 存在插入或缺失: 成员在同一模板 region 中存在插入、缺失或位移
- 模型可见层级范围: messages:Role:message:role:system:-/messages:VisibleText:message:system:content:system:-

#### 优化启示

- **评估将中途变化改为尾部追加**
- **评估将易变内容后移到稳定上下文之后**: 同一逻辑位置的变化过早阻断了后续稳定前缀

<a id="缺陷-defect-4943324756b0dee1af960586"></a>

### 等价 JSON 序列化不一致 · account-context · $.messages\[0\].content

[↑ 返回 Top K](#top-k)

- 比较组: window=`1796115600` endpoint=`demo-gateway/chat/completions` model=`demo-model` schema=`openai-compatible-chat/v1`
- Agent: `account-context`
- KV namespace: `synthetic-demo`
- P1 公共前缀 20 bytes → X 同一位置内容不同 → P2 恢复稳定 273 bytes（支持 4 条）

#### 真实请求上下文对比

<svg xmlns="http://www.w3.org/2000/svg" font-family="system-ui,sans-serif" font-size="15" fill="#17202a" role="img" aria-labelledby="chart-title-defect-4943324756b0dee1af960586 chart-desc-defect-4943324756b0dee1af960586" viewBox="0 0 1360 698" width="1360" height="698">
<title id="chart-title-defect-4943324756b0dee1af960586">真实请求上下文对比</title>
<desc id="chart-desc-defect-4943324756b0dee1af960586">从上到下：前部上下文 → 各请求的变化内容 → 后续相同上下文。</desc>
<defs><marker id="arrow-defect-4943324756b0dee1af960586" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10Z" fill="#687786" /></marker></defs>
<path d="M680 114 C680 154 170 154 170 194" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" /><path d="M170 336 C170 400 680 400 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" /><path d="M680 114 C680 154 500 154 500 194" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" /><path d="M500 336 C500 400 680 400 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" /><path d="M680 114 C680 154 830 154 830 194" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" /><path d="M830 384 C830 424 680 424 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" /><path d="M680 114 C680 154 1160 154 1160 194" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" /><path d="M1160 336 C1160 400 680 400 680 464" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-4943324756b0dee1af960586)" />
<g transform="translate(530 20)">
  <rect width="300" height="94" rx="8" fill="#e7f1fa" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P1 · 前部上下文</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
  </g>
</g>
<g transform="translate(20 194)">
  <rect width="300" height="142" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X1</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">{ &#34;tier&#34;: &#34;enterprise&#34;, &#34;region&#34;: &#34;e</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">ast&#34; }</text>
  </g>
</g>
<g transform="translate(350 194)">
  <rect width="300" height="142" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X2</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">{&#34;region&#34;:&#34;east&#34;,&#34;tier&#34;:&#34;enterprise&#34;</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">}</text>
  </g>
</g>
<g transform="translate(680 194)">
  <rect width="300" height="190" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X3</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">{</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">  &#34;region&#34;: &#34;east&#34;, &#34;tier&#34;: &#34;enterpr</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">ise&#34;</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">}</text>
  </g>
</g>
<g transform="translate(1010 194)">
  <rect width="300" height="142" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X4</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">1/4 请求 · 25.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">{&#34;tier&#34;:&#34;enterprise&#34;,&#34;region&#34;:&#34;east&#34;</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">}</text>
  </g>
</g>
<g transform="translate(530 464)">
  <rect width="300" height="214" rx="8" fill="#fff6df" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P2 · 相同但被阻断</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">先核对订单状态和商品类型，再解释适用</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">条款。退款金额以订单实付为准。遇到条</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">款冲突应转交人工审核，不得擅自承诺赔</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">付。答复需要包含判断依据、所需材料和</text>
    <text x="0" y="175" font-size="13" font-family="monospace" xml:space="preserve">下一步操作，不暴露其他客户的信息。</text>
  </g>
</g>
</svg>

#### X 变体

- 1 条请求; 代表请求: #1; 42 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`{ "tier": "enterprise", "region": "east" }`

- 1 条请求; 代表请求: #2; 37 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`{"region":"east","tier":"enterprise"}`

- 1 条请求; 代表请求: #3; 44 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`{ "region": "east", "tier": "enterprise" }`

- 1 条请求; 代表请求: #4; 37 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`{"tier":"enterprise","region":"east"}`

#### 已确认事实

- 内容持续变化: 观察到 4 个内容变体
- 模型可见层级范围: messages:VisibleText:message:system:content:system:-
- 结构化数据等价: 模型可见 JSON 的语法树严格相等，但原始文本表示不同

#### 优化启示

- **使用确定的模型可见序列化格式**: 固定对象键序、空白、换行与转义策略
- **评估将易变内容后移到稳定上下文之后**: 同一逻辑位置的变化过早阻断了后续稳定前缀

<a id="缺陷-defect-3b54ae102998810e37c34444"></a>

### 上下文块顺序漂移 · tool-router · $.tools\[0\]

[↑ 返回 Top K](#top-k)

- 比较组: window=`1796115600` endpoint=`demo-gateway/chat/completions` model=`demo-model` schema=`openai-compatible-chat/v1`
- Agent: `tool-router`
- KV namespace: `synthetic-demo`
- P1 公共前缀 11 bytes → X 移动或重排 → P2 恢复稳定 377 bytes（支持 4 条）

#### 真实请求上下文对比

<svg xmlns="http://www.w3.org/2000/svg" font-family="system-ui,sans-serif" font-size="15" fill="#17202a" role="img" aria-labelledby="chart-title-defect-3b54ae102998810e37c34444 chart-desc-defect-3b54ae102998810e37c34444" viewBox="0 0 700 770" width="700" height="770">
<title id="chart-title-defect-3b54ae102998810e37c34444">真实请求上下文对比</title>
<desc id="chart-desc-defect-3b54ae102998810e37c34444">从上到下：前部上下文 → 各请求的变化内容 → 后续相同上下文。</desc>
<defs><marker id="arrow-defect-3b54ae102998810e37c34444" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10Z" fill="#687786" /></marker></defs>
<path d="M350 114 C350 154 170 154 170 194" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3b54ae102998810e37c34444)" /><path d="M170 408 C170 448 350 448 350 488" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3b54ae102998810e37c34444)" /><path d="M350 114 C350 154 500 154 500 194" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3b54ae102998810e37c34444)" /><path d="M500 408 C500 448 350 448 350 488" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3b54ae102998810e37c34444)" />
<g transform="translate(200 20)">
  <rect width="300" height="94" rx="8" fill="#e7f1fa" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P1 · 前部上下文</text>
  <g transform="translate(13 0)">
  </g>
</g>
<g transform="translate(20 194)">
  <rect width="300" height="214" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X1</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">2/4 请求 · 50.0%</text>
  <g transform="translate(13 0)">
    <text x="0" y="55" font-size="13" font-family="monospace" xml:space="preserve">{&#34;function&#34;:{&#34;description&#34;:&#34;按工单编</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">号查询处理状态，返回负责人、进展和最</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">近一次更新时间。&#34;,&#34;name&#34;:&#34;lookup_tic</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">ket&#34;,&#34;parameters&#34;:{&#34;properties&#34;:{&#34;qu</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">ery&#34;:{&#34;type&#34;:&#34;string&#34;}},&#34;type&#34;:&#34;obje</text>
    <text x="0" y="175" font-size="13" font-family="monospace" xml:space="preserve">ct&#34;}},&#34;typ</text>
  </g>
</g>
<g transform="translate(350 194)">
  <rect width="300" height="214" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X2</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">2/4 请求 · 50.0%</text>
  <g transform="translate(13 0)">
    <text x="0" y="55" font-size="13" font-family="monospace" xml:space="preserve">{&#34;function&#34;:{&#34;description&#34;:&#34;按关键词</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">检索用户有权限访问的内部文档，返回标</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">题、段落和来源。&#34;,&#34;name&#34;:&#34;search_doc</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">uments&#34;,&#34;parameters&#34;:{&#34;properties&#34;:{</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">&#34;query&#34;:{&#34;type&#34;:&#34;string&#34;}},&#34;type&#34;:&#34;o</text>
    <text x="0" y="175" font-size="13" font-family="monospace" xml:space="preserve">bject&#34;}},&#34;</text>
  </g>
</g>
<g transform="translate(200 488)">
  <rect width="300" height="262" rx="8" fill="#fff6df" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P2 · 相同但被阻断</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">回答内部文档问题时，每个结论应注明文</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">档标题与章节。只使用当前用户有权限访</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">问的材料，不把推断当作已确认事实。多</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">个来源互相矛盾时分别陈述依据；没有足</text>
    <text x="0" y="175" font-size="13" font-family="monospace" xml:space="preserve">够证据时说明缺失的信息。输出按结论、</text>
    <text x="0" y="199" font-size="13" font-family="monospace" xml:space="preserve">依据、待确认事项排列，保留原文中的版</text>
    <text x="0" y="223" font-size="13" font-family="monospace" xml:space="preserve">本号与适用条件。</text>
  </g>
</g>
</svg>

#### X 变体

- 2 条请求; 代表请求: #1; 471 bytes
  - 位置: `$.tools[0]`;`$.tools[1]`
`{"function":{"description":"按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。","name":"lookup_ticket","parameters":{"properties":{"query":{"type":"string"}},"type":"object"}},"typ`

- 2 条请求; 代表请求: #2; 471 bytes
  - 位置: `$.tools[0]`;`$.tools[1]`
`{"function":{"description":"按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。","name":"search_documents","parameters":{"properties":{"query":{"type":"string"}},"type":"object"}},"`

#### 已确认事实

- 存在可证明的移动或重排: 稳定且唯一的元素身份可一一对应，但顺序不同
- 模型可见层级范围: tools:ToolDefinition:tool-definition:-:lookup\_ticket/tools:ToolDefinition:tool-definition:-:search\_documents

#### 优化启示

- **使用稳定且确定的元素生成顺序**

<a id="缺陷-defect-3e38ec50184178a3e814dfc3"></a>

### 固定内容版本不一致 · support-policy · $.messages\[0\].content

[↑ 返回 Top K](#top-k)

- 比较组: window=`1796115600` endpoint=`demo-gateway/chat/completions` model=`demo-model` schema=`openai-compatible-chat/v1`
- Agent: `support-policy`
- KV namespace: `synthetic-demo`
- P1 公共前缀 63 bytes → X 同一位置内容不同 → P2 恢复稳定 289 bytes（支持 4 条）

#### 真实请求上下文对比

<svg xmlns="http://www.w3.org/2000/svg" font-family="system-ui,sans-serif" font-size="15" fill="#17202a" role="img" aria-labelledby="chart-title-defect-3e38ec50184178a3e814dfc3 chart-desc-defect-3e38ec50184178a3e814dfc3" viewBox="0 0 700 698" width="700" height="698">
<title id="chart-title-defect-3e38ec50184178a3e814dfc3">真实请求上下文对比</title>
<desc id="chart-desc-defect-3e38ec50184178a3e814dfc3">从上到下：前部上下文 → 各请求的变化内容 → 后续相同上下文。</desc>
<defs><marker id="arrow-defect-3e38ec50184178a3e814dfc3" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10Z" fill="#687786" /></marker></defs>
<path d="M350 162 C350 202 170 202 170 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3e38ec50184178a3e814dfc3)" /><path d="M170 360 C170 400 350 400 350 440" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3e38ec50184178a3e814dfc3)" /><path d="M350 162 C350 202 500 202 500 242" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3e38ec50184178a3e814dfc3)" /><path d="M500 360 C500 400 350 400 350 440" fill="none" stroke="#687786" stroke-width="2" marker-end="url(#arrow-defect-3e38ec50184178a3e814dfc3)" />
<g transform="translate(200 20)">
  <rect width="300" height="142" rx="8" fill="#e7f1fa" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P1 · 前部上下文</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">你是订单客服助手。</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">退货规则：</text>
  </g>
</g>
<g transform="translate(20 242)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X1</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">2/4 请求 · 50.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">十五</text>
  </g>
</g>
<g transform="translate(350 242)">
  <rect width="300" height="118" rx="8" fill="#fff0ef" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">X2</text>
  <rect x="45" y="9" width="122" height="20" rx="5" fill="#f8d8d4" />
  <text x="51" y="23" font-size="11" font-family="monospace" fill="#843c36">2/4 请求 · 50.0%</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">七</text>
  </g>
</g>
<g transform="translate(200 440)">
  <rect width="300" height="238" rx="8" fill="#fff6df" stroke="#8595a5" />
  <text x="13" y="24" font-weight="600">P2 · 相同但被阻断</text>
  <g transform="translate(13 0)">
    <rect x="0" y="40" width="72" height="21" rx="5" fill="#d9e8ff" />
    <text x="8" y="55" font-size="13" font-family="monospace" xml:space="preserve">system</text>
    <text x="0" y="79" font-size="13" font-family="monospace" xml:space="preserve">天内支持退货。</text>
    <text x="0" y="103" font-size="13" font-family="monospace" xml:space="preserve">先核对订单状态和商品类型，再解释适用</text>
    <text x="0" y="127" font-size="13" font-family="monospace" xml:space="preserve">条款。退款金额以订单实付为准。遇到条</text>
    <text x="0" y="151" font-size="13" font-family="monospace" xml:space="preserve">款冲突应转交人工审核，不得擅自承诺赔</text>
    <text x="0" y="175" font-size="13" font-family="monospace" xml:space="preserve">付。答复需要包含判断依据、所需材料和</text>
    <text x="0" y="199" font-size="13" font-family="monospace" xml:space="preserve">下一步操作，不暴露其他客户的信息。</text>
  </g>
</g>
</svg>

#### X 变体

- 2 条请求; 代表请求: #1; 6 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`十五`

- 2 条请求; 代表请求: #2; 3 bytes
  - 位置: `$.messages[0].content`

<span style="background:#d9e8ff;padding:2px 8px;border-radius:5px;color:#17202a">system</span>

`七`

#### 已确认事实

- 少数固定版本: 观察到 2 个内容变体
- 模型可见层级范围: messages:VisibleText:message:system:content:system:-

#### 优化启示

- **统一稳定内容的配置或模板版本**: 同一逻辑位置的变化过早阻断了后续稳定前缀

## 会话上下文刷新与前缀复用

同一 session 内的相邻请求本应保持 append-only。每轮前缀复用度 = 与上一条请求的公共前缀字节 / 上一条内容性上下文总字节；低于 100% 表示上一条上下文未被完整保留，会废弃原有 KVC 前缀。

| 指标 | 数值 |
|---|---:|
| 会话 | 8 |
| 请求 | 35 |
| 上下文刷新警告 | 19 |
| 发生刷新的会话 | 7 |
| 当前前缀复用占比 | 31.0% |
| 废弃前缀 | 9392 B |

端点: `demo-gateway/chat/completions`. 模型: `demo-model`.

### 上下文刷新警告（7 个会话）

| 会话 | 请求 | 刷新 | 首次刷新 | 事件 | 最低前缀复用度 | 废弃前缀 | 当前复用率 | 逐轮 |
|---|---:|---:|---|---|---:|---:|---:|---|
| `tool-router` | 4 | 3 | 1 → 2 | 重排×3 | 4% | 2499 B | 5% | 4% → 4% → 4% |
| `release-long-context` | 4 | 3 | 1 → 2 | 重置×3 | 51% | 2113 B | 51% | 51% → 51% → 51% |
| `user-memory` | 4 | 3 | 1 → 2 | 分叉×3 | 15% | 1275 B | 19% | 15% → 17% → 17% |
| `coding-time` | 4 | 3 | 1 → 2 | 重置×3 | 17% | 1207 B | 20% | 18% → 18% → 17% |
| `account-context` | 4 | 3 | 1 → 2 | 重置×3 | 0% | 1029 B | 5% | 0% → 0% → 0% |
| `support-policy` | 4 | 3 | 1 → 2 | 重置×3 | 11% | 987 B | 15% | 12% → 11% → 12% |
| `incident-refresh` | 7 | 1 | 4 → 5 | 追加×5 / 重置×1 | 0% | 282 B | 62% | 100% → 100% → 100% → 0% → 100% → 100% |

### 会话明细（1）

| 会话 | 请求 | 刷新 | 首次刷新 | 事件 | 最低前缀复用度 | 废弃前缀 | 当前复用率 | 逐轮 |
|---|---:|---:|---|---|---:|---:|---:|---|
| `incident-append-only` | 4 | 0 | — | 追加×3 | 100% | 0 B | 65% | 100% → 100% → 100% |

#### 会话事件：`tool-router`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 重排 | 刷新 | #1 | #2 | 1 units / 42 B | 31 B | 4% | 833 B | 878 B | 237 B | 未变化 | `工具定义 [lookup_ticket]：{"function":{"description":"按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。","nam… → 工具定义 [search_documents]：{"function":{"description":"按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。","nam… → 系统：回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别… → 用户：查询发布审批工单及其关联文档。` |
| 2 → 3 | 重排 | 刷新 | #2 | #3 | 1 units / 42 B | 31 B | 4% | 833 B | 878 B | 234 B | 未变化 | `工具定义 [search_documents]：{"function":{"description":"按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。","nam… → 工具定义 [lookup_ticket]：{"function":{"description":"按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。","nam… → 系统：回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别… → 用户：查询发布审批工单及其关联文档。` |
| 3 → 4 | 重排 | 刷新 | #3 | #4 | 1 units / 42 B | 31 B | 4% | 833 B | 878 B | 237 B | 未变化 | `工具定义 [lookup_ticket]：{"function":{"description":"按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。","nam… → 工具定义 [search_documents]：{"function":{"description":"按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。","nam… → 系统：回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别… → 用户：查询发布审批工单及其关联文档。` |

#### 会话事件：`release-long-context`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 重置 | 刷新 | #1 | #2 | 2 units / 756 B | 736 B | 51% | 704 B | 720 B | 0 B | 未变化 | `系统：你是生产发布审核助手，依据以下团队规则审查变更。 变更必须关联需求编号、负责人、影响服务和预计发布窗口。 数据库迁移需要同时说明… → 用户：请审核订单服务的连接池配置变更。` |
| 2 → 3 | 重置 | 刷新 | #2 | #3 | 2 units / 756 B | 736 B | 51% | 704 B | 720 B | 0 B | 未变化 | `系统：你是生产发布审核助手，依据以下团队规则审查变更。 变更必须关联需求编号、负责人、影响服务和预计发布窗口。 数据库迁移需要同时说明… → 用户：请审核订单服务的连接池配置变更。` |
| 3 → 4 | 重置 | 刷新 | #3 | #4 | 2 units / 755 B | 735 B | 51% | 705 B | 721 B | 0 B | 未变化 | `系统：你是生产发布审核助手，依据以下团队规则审查变更。 变更必须关联需求编号、负责人、影响服务和预计发布窗口。 数据库迁移需要同时说明… → 用户：请审核订单服务的连接池配置变更。` |

#### 会话事件：`user-memory`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 分叉 | 刷新 | #1 | #2 | 4 units / 95 B | 69 B | 15% | 384 B | 483 B | 400 B | 未变化 | `系统：你是团队研发助手，协助维护订单服务与发布流程。 → 系统：<memory>用户记忆：偏好先给结论，再列出操作步骤。</memory> → 系统：回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别… → 用户：介绍生产发布的注意事项。` |
| 2 → 3 | 分叉 | 刷新 | #2 | #3 | 4 units / 118 B | 92 B | 17% | 438 B | 475 B | 0 B | 未变化 | `系统：你是团队研发助手，协助维护订单服务与发布流程。 → 系统：<memory>用户记忆：维护订单服务，发布前需要值班负责人审批。</memory> → 系统：回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别… → 用户：介绍生产发布的注意事项。` |
| 3 → 4 | 分叉 | 刷新 | #3 | #4 | 4 units / 118 B | 92 B | 17% | 453 B | 471 B | 0 B | 未变化 | `系统：你是团队研发助手，协助维护订单服务与发布流程。 → 系统：<memory>用户记忆：工作区使用中文文档，示例命令使用 Bash。</memory> → 系统：回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别… → 用户：介绍生产发布的注意事项。` |

#### 会话事件：`coding-time`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 重置 | 刷新 | #1 | #2 | 2 units / 108 B | 88 B | 18% | 401 B | 417 B | 0 B | 未变化 | `系统：你是研发助手，负责维护订单服务。 工作区信息更新时间：2026-11-29 10:12。 先阅读仓库入口、接口契约与现有测试，再… → 用户：请检查当前模块的错误处理。` |
| 2 → 3 | 重置 | 刷新 | #2 | #3 | 2 units / 107 B | 87 B | 18% | 402 B | 418 B | 0 B | 未变化 | `系统：你是研发助手，负责维护订单服务。 工作区信息更新时间：2026-11-30 18:26。 先阅读仓库入口、接口契约与现有测试，再… → 用户：请检查当前模块的错误处理。` |
| 3 → 4 | 重置 | 刷新 | #3 | #4 | 2 units / 105 B | 85 B | 17% | 404 B | 420 B | 0 B | 未变化 | `系统：你是研发助手，负责维护订单服务。 工作区信息更新时间：2026-12-01 08:41。 先阅读仓库入口、接口契约与现有测试，再… → 用户：请检查当前模块的错误处理。` |

#### 会话事件：`account-context`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 重置 | 刷新 | #1 | #2 | 2 units / 21 B | 1 B | 0% | 339 B | 366 B | 0 B | 未变化 | `系统：{ "tier": "enterprise", "region": "east" } → 系统：先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应转交人工审核，不得擅自承诺赔付。答复需要包含判断… → 用户：说明当前账户的服务范围。` |
| 2 → 3 | 重置 | 刷新 | #2 | #3 | 2 units / 21 B | 1 B | 0% | 344 B | 368 B | 0 B | 未变化 | `系统：{ "region": "east", "tier": "enterprise" } → 系统：先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应转交人工审核，不得擅自承诺赔付。答复需要包含判断… → 用户：说明当前账户的服务范围。` |
| 3 → 4 | 重置 | 刷新 | #3 | #4 | 2 units / 21 B | 1 B | 0% | 346 B | 361 B | 0 B | 未变化 | `系统：{"tier":"enterprise","region":"east"} → 系统：先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应转交人工审核，不得擅自承诺赔付。答复需要包含判断… → 用户：说明当前账户的服务范围。` |

#### 会话事件：`support-policy`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 重置 | 刷新 | #1 | #2 | 2 units / 63 B | 43 B | 12% | 328 B | 347 B | 0 B | 未变化 | `系统：你是订单客服助手。 退货规则：十五天内支持退货。 先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突… → 用户：这笔订单应如何申请退货？` |
| 2 → 3 | 重置 | 刷新 | #2 | #3 | 2 units / 63 B | 43 B | 11% | 331 B | 344 B | 0 B | 未变化 | `系统：你是订单客服助手。 退货规则：七天内支持退货。 先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应… → 用户：这笔订单应如何申请退货？` |
| 3 → 4 | 重置 | 刷新 | #3 | #4 | 2 units / 63 B | 43 B | 12% | 328 B | 347 B | 0 B | 未变化 | `系统：你是订单客服助手。 退货规则：十五天内支持退货。 先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突… → 用户：这笔订单应如何申请退货？` |

#### 会话事件：`incident-refresh`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 追加 | — | #1 | #2 | 3 units / 93 B | 75 B | 100% | 0 B | 87 B | 12 B | 未变化 | `用户：请排查订单服务偶发的超时，先查看最近一小时的请求。 → 助手：已定位到支付回调队列积压，需要检查下游响应。` |
| 2 → 3 | 追加 | — | #2 | #3 | 5 units / 168 B | 141 B | 100% | 0 B | 82 B | 12 B | 未变化 | `用户：请排查订单服务偶发的超时，先查看最近一小时的请求。 → 助手：已定位到支付回调队列积压，需要检查下游响应。 → 用户：下游接口的错误率没有升高，请继续检查线程池。` |
| 3 → 4 | 追加 | — | #3 | #4 | 7 units / 238 B | 207 B | 100% | 0 B | 96 B | 12 B | 未变化 | `用户：请排查订单服务偶发的超时，先查看最近一小时的请求。 → 助手：已定位到支付回调队列积压，需要检查下游响应。 → 用户：下游接口的错误率没有升高，请继续检查线程池。 → 助手：线程池等待时间上升，建议核对并发配置和连接池容量。` |
| 4 → 5 | 重置 | 刷新 | #4 | #5 | 2 units / 18 B | 0 B | 0% | 282 B | 148 B | 0 B | 未变化 | `用户：排障摘要：订单超时与线程池等待相关，下游错误率正常。 → 用户：请比较高峰和低峰时段的连接池使用量。` |
| 5 → 6 | 追加 | — | #5 | #6 | 5 units / 154 B | 132 B | 100% | 0 B | 87 B | 12 B | 未变化 | `用户：排障摘要：订单超时与线程池等待相关，下游错误率正常。 → 用户：请比较高峰和低峰时段的连接池使用量。 → 助手：高峰连接池使用量达到上限，准备检查等待队列。` |
| 6 → 7 | 追加 | — | #6 | #7 | 7 units / 229 B | 198 B | 100% | 0 B | 55 B | 12 B | 未变化 | `用户：排障摘要：订单超时与线程池等待相关，下游错误率正常。 → 用户：请比较高峰和低峰时段的连接池使用量。 → 助手：高峰连接池使用量达到上限，准备检查等待队列。 → 用户：给出下一步需要采集的指标。` |

#### 会话事件：`incident-append-only`

| 轮次 | 类型 | 风险 | 前一请求 | 后一请求 | 结构前缀 | 保留前缀 | 前缀复用度 | 废弃前缀 | 重算 | 可恢复稳定 | 比较域 | 块结构 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 → 2 | 追加 | — | #1 | #2 | 3 units / 93 B | 75 B | 100% | 0 B | 87 B | 12 B | 未变化 | `用户：请排查订单服务偶发的超时，先查看最近一小时的请求。 → 助手：已定位到支付回调队列积压，需要检查下游响应。` |
| 2 → 3 | 追加 | — | #2 | #3 | 5 units / 168 B | 141 B | 100% | 0 B | 82 B | 12 B | 未变化 | `用户：请排查订单服务偶发的超时，先查看最近一小时的请求。 → 助手：已定位到支付回调队列积压，需要检查下游响应。 → 用户：下游接口的错误率没有升高，请继续检查线程池。` |
| 3 → 4 | 追加 | — | #3 | #4 | 7 units / 238 B | 207 B | 100% | 0 B | 96 B | 12 B | 未变化 | `用户：请排查订单服务偶发的超时，先查看最近一小时的请求。 → 助手：已定位到支付回调队列积压，需要检查下游响应。 → 用户：下游接口的错误率没有升高，请继续检查线程池。 → 助手：线程池等待时间上升，建议核对并发配置和连接池容量。` |

## KV 缓存命中率

命中率 = cached_tokens / prompt_tokens（真实 usage）；无 usage 时按与会话内上一条请求的上下文公共前缀估算，并在“口径”列标注。

| 请求 | 平均命中率 | 真实 usage | 估算 |
|---:|---:|---:|---:|
| 35 | 26.1% | 35 | 0 |

<details>
<summary>会话 account-context · 4 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `account-context` | 1 | #1 | 110 | 0 | 110 | 18 | — | — | 0.0% | — | 真实 | — |
| `account-context` | 2 | #2 | 111 | 8 | 103 | 18 | — | — | 7.2% | +7.2pp | 真实 | — |
| `account-context` | 3 | #3 | 112 | 8 | 104 | 18 | — | — | 7.1% | -0.1pp | 真实 | — |
| `account-context` | 4 | #4 | 110 | 8 | 102 | 18 | — | — | 7.3% | +0.1pp | 真实 | — |

</details>

<details>
<summary>会话 coding-time · 4 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `coding-time` | 1 | #1 | 138 | 0 | 138 | 18 | — | — | 0.0% | — | 真实 | — |
| `coding-time` | 2 | #2 | 138 | 30 | 108 | 18 | — | — | 21.7% | +21.7pp | 真实 | — |
| `coding-time` | 3 | #3 | 138 | 29 | 109 | 18 | — | — | 21.0% | -0.7pp | 真实 | — |
| `coding-time` | 4 | #4 | 138 | 29 | 109 | 18 | — | — | 21.0% | +0.0pp | 真实 | — |

</details>

<details>
<summary>会话 incident-append-only · 4 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `incident-append-only` | 1 | #1 | 26 | 0 | 26 | 18 | — | — | 0.0% | — | 真实 | — |
| `incident-append-only` | 2 | #2 | 51 | 26 | 25 | 18 | — | — | 51.0% | +51.0pp | 真实 | — |
| `incident-append-only` | 3 | #3 | 75 | 51 | 24 | 18 | — | — | 68.0% | +17.0pp | 真实 | — |
| `incident-append-only` | 4 | #4 | 102 | 75 | 27 | 18 | — | — | 73.5% | +5.5pp | 真实 | — |

</details>

<details>
<summary>会话 incident-refresh · 7 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `incident-refresh` | 1 | #1 | 26 | 0 | 26 | 18 | 180 ms | 850 ms | 0.0% | — | 真实 | — |
| `incident-refresh` | 2 | #2 | 51 | 26 | 25 | 18 | 55 ms | 880 ms | 51.0% | +51.0pp | 真实 | — |
| `incident-refresh` | 3 | #3 | 75 | 51 | 24 | 18 | 50 ms | 910 ms | 68.0% | +17.0pp | 真实 | — |
| `incident-refresh` | 4 | #4 | 102 | 75 | 27 | 18 | 48 ms | 940 ms | 73.5% | +5.5pp | 真实 | — |
| `incident-refresh` | 5 | #5 | 48 | 7 | 41 | 18 | 210 ms | 970 ms | 14.6% | -58.9pp | 真实 | — |
| `incident-refresh` | 6 | #6 | 73 | 48 | 25 | 18 | 60 ms | 1000 ms | 65.8% | +51.2pp | 真实 | — |
| `incident-refresh` | 7 | #7 | 90 | 73 | 17 | 18 | 55 ms | 1030 ms | 81.1% | +15.4pp | 真实 | — |

</details>

<details>
<summary>会话 release-long-context · 4 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `release-long-context` | 1 | #1 | 380 | 0 | 380 | 18 | — | — | 0.0% | — | 真实 | — |
| `release-long-context` | 2 | #2 | 380 | 194 | 186 | 18 | — | — | 51.1% | +51.1pp | 真实 | — |
| `release-long-context` | 3 | #3 | 380 | 194 | 186 | 18 | — | — | 51.1% | +0.0pp | 真实 | — |
| `release-long-context` | 4 | #4 | 380 | 194 | 186 | 18 | — | — | 51.1% | +0.0pp | 真实 | — |

</details>

<details>
<summary>会话 support-policy · 4 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `support-policy` | 1 | #1 | 108 | 0 | 108 | 18 | — | — | 0.0% | — | 真实 | — |
| `support-policy` | 2 | #2 | 109 | 18 | 91 | 18 | — | — | 16.5% | +16.5pp | 真实 | — |
| `support-policy` | 3 | #3 | 108 | 18 | 90 | 18 | — | — | 16.7% | +0.2pp | 真实 | — |
| `support-policy` | 4 | #4 | 109 | 18 | 91 | 18 | — | — | 16.5% | -0.2pp | 真实 | — |

</details>

<details>
<summary>会话 tool-router · 4 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `tool-router` | 1 | #1 | 232 | 0 | 232 | 18 | — | — | 0.0% | — | 真实 | — |
| `tool-router` | 2 | #2 | 232 | 10 | 222 | 18 | — | — | 4.3% | +4.3pp | 真实 | — |
| `tool-router` | 3 | #3 | 232 | 10 | 222 | 18 | — | — | 4.3% | +0.0pp | 真实 | — |
| `tool-router` | 4 | #4 | 232 | 10 | 222 | 18 | — | — | 4.3% | +0.0pp | 真实 | — |

</details>

<details>
<summary>会话 user-memory · 4 请求</summary>

| 会话 | 序号 | 请求 | prompt | hit(cached) | miss | output | TTFT | 总耗时 | 命中率 | Δ | 口径 | 明细 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `user-memory` | 1 | #1 | 136 | 0 | 136 | 18 | — | — | 0.0% | — | 真实 | — |
| `user-memory` | 2 | #2 | 163 | 32 | 131 | 18 | — | — | 19.6% | +19.6pp | 真实 | — |
| `user-memory` | 3 | #3 | 167 | 38 | 129 | 18 | — | — | 22.8% | +3.1pp | 真实 | — |
| `user-memory` | 4 | #4 | 166 | 38 | 128 | 18 | — | — | 22.9% | +0.1pp | 真实 | — |

</details>

## 模板前缀树

- P：稳定片段，区间内所有成员内容一致，可被后续请求复用。
- X：变体片段，成员在这里分叉。
- X（缺陷）：该分叉阻断了其后的稳定前缀，已被判为结构缺陷。
- 支持度 3/4：4 个成员请求中有 3 个包含该片段。

| 模板 | 模板请求数 | 稳定字节 | 变体片段 | 缺陷片段 |
|---|---|---:|---:|---:|
| [模板 1](#模板-602b2fb3aff610f1833db3378950e9105ba46420e521ae2abf7d4fd87f01953f) | 4 | 1470 B | 1 | 1 |
| [模板 2](#模板-715cbd446a860de9b455e405a7e7315a62ed8ee04d0a058d84dad4b1a9803346) | 4 | 514 B | 1 | 1 |
| [模板 3](#模板-819b1e7f1a698e96c15ff168d1c3d05fa5361fc410d050476c04333bd2a970da) | 4 | 404 B | 1 | 1 |
| [模板 4](#模板-a306e9442b5bf237a74498ea39dc1a0cf54438a7fd49cdcb225aa60711c496e4) | 4 | 345 B | 1 | 1 |
| [模板 5](#模板-bd12a6fcbefd4b114448f0e892e0eab34e48439588ab64d9a59b16b6443fe296) | 4 | 449 B | 2 | 2 |
| [模板 6](#模板-fbda55dc615c9db9f10543451bb5779746072390adc228df39cd7fa9a72f4611) | 4 | 495 B | 2 | 2 |

<a id="模板-602b2fb3aff610f1833db3378950e9105ba46420e521ae2abf7d4fd87f01953f"></a>

### 模板 1

- 4 个成员请求；结构片段 8 个（P 7 / X 1）。

| 指标 | 数值 |
|---|---:|
| 稳定字节 | 1470 B |
| 变体区字节 | 6 B |
| 变体总数 | 4 |
| 缺失变体 | 0 |
| 缺陷片段 | 1 |

#### 复用分布

| 区域 | 字节 | 占比 |
|---|---:|---:|
| 稳定前缀 | 1470 B | 99.6% |
| 变体/缺失区 | 6 B | 0.4% |

首个分叉点之前累计稳定前缀 754 B。

首个分叉点在第 4 段「`-11-19`」，4/4 个成员包含该片段（100%）。

#### 各片段覆盖率

| 片段序号 | 类型 | 覆盖请求数 | 片段覆盖率 |
|---:|---|---:|---:|
| 0 | P | 4/4 | 100.0% |
| 1 | P | 4/4 | 100.0% |
| 2 | P | 4/4 | 100.0% |
| 3 | X | 4/4 | 100.0% |
| 4 | P | 4/4 | 100.0% |
| 5 | P | 4/4 | 100.0% |
| 6 | P | 4/4 | 100.0% |
| 7 | P | 4/4 | 100.0% |

#### 结构骨架

##### 片段 #0 · P · messages:start

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..14`; unit #0
- 字节数: 14 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:start
```

##### 片段 #1 · P · system

- 类型: P
- 来源: `$.messages[0].role`; role=`system`
- 位置: `bytes 0..6`; unit #1
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #2 · P · 你是生产发布审核助手，依据以下团队规则审查变更。 变更必须关联需求编号、负责人、影响服务和预计发布窗口。 数据库迁移需要同时说明旧版本兼容策略和回滚步骤。 涉及支付链路时，先核对幂等键、重试上

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 0..734`; unit #2
- 字节数: 734 B; 支持度: 4/4 (100%)

内容样本:

```text
你是生产发布审核助手，依据以下团队规则审查变更。
变更必须关联需求编号、负责人、影响服务和预计发布窗口。
数据库迁移需要同时说明旧版本兼容策略和回滚步骤。
涉及支付链路时，先核对幂等键、重试上限和超时设置。
发布前检查告警基线，确认错误率和延迟没有异常波动。
流量按小比例逐步切换，每一步记录观察时间和验收结果。
配置变更须明确默认值、覆盖范围以及配置生效方式。
所有操作记录保留执行人、时间和关联工单，便于复盘。
审核结论应区分已验证事项和待处理事项，并指明负责人。
团队规则结束。
本次审核日期：2026
```

##### 片段 #3 · X · -11-19

- 类型: X (缺陷)
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 734..740`; unit #2
- 字节数: 6 B; 支持度: 4/4 (100%)

变体:

| 变体 | 次数 |
|---|---:|
| `-11-19` | 1 |
| `-12-01` | 1 |
| `-09-23` | 1 |
| `-10-08` | 1 |

关联缺陷:

- [`defect-bdaacbcedef116ed4513913c`](#缺陷-defect-bdaacbcedef116ed4513913c)

- 覆盖请求 4 / 4：`2b6e88ce373d…`、`63c315c3a13b…`、`651d887e1500…`、`6ac851f74dce…`

##### 片段 #4 · P · 发布操作手册： 第一步：检查构建产物、版本号与审批记录是否一致。 第二步：确认备份完成，并在隔离环境验证恢复步骤。 第三步：选择一台实例部署，执行登录、下单和退款检查。 第四步：观察日志中的

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 740..1392`; unit #2
- 字节数: 652 B; 支持度: 4/4 (100%)

内容样本:

```text

发布操作手册：
第一步：检查构建产物、版本号与审批记录是否一致。
第二步：确认备份完成，并在隔离环境验证恢复步骤。
第三步：选择一台实例部署，执行登录、下单和退款检查。
第四步：观察日志中的错误类型，核对新旧版本指标差异。
第五步：逐批扩大流量，每批完成后确认业务指标正常。
第六步：若错误率超出阈值，暂停扩容并执行预定回滚。
第七步：记录最终版本、部署范围和遗留问题处理计划。
第八步：通知值班人员接手观察，并归档本次发布记录。
操作手册结束。
```

##### 片段 #5 · P · user

- 类型: P
- 来源: `$.messages[1].role`; role=`user`
- 位置: `bytes 0..4`; unit #3
- 字节数: 4 B; 支持度: 4/4 (100%)

内容样本:

```text
user
```

##### 片段 #6 · P · 请审核订单服务的连接池配置变更。

- 类型: P
- 来源: `$.messages[1].content`; role=`user`
- 位置: `bytes 0..48`; unit #4
- 字节数: 48 B; 支持度: 4/4 (100%)

内容样本:

```text
请审核订单服务的连接池配置变更。
```

##### 片段 #7 · P · messages:end

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..12`; unit #5
- 字节数: 12 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:end
```

[返回模板列表](#模板前缀树)

<a id="模板-715cbd446a860de9b455e405a7e7315a62ed8ee04d0a058d84dad4b1a9803346"></a>

### 模板 2

- 4 个成员请求；结构片段 8 个（P 7 / X 1）。

| 指标 | 数值 |
|---|---:|
| 稳定字节 | 514 B |
| 变体区字节 | 11 B |
| 变体总数 | 4 |
| 缺失变体 | 0 |
| 缺陷片段 | 1 |

#### 复用分布

| 区域 | 字节 | 占比 |
|---|---:|---:|
| 稳定前缀 | 514 B | 97.9% |
| 变体/缺失区 | 11 B | 2.1% |

首个分叉点之前累计稳定前缀 104 B。

首个分叉点在第 4 段「`11-29 10:12`」，4/4 个成员包含该片段（100%）。

#### 各片段覆盖率

| 片段序号 | 类型 | 覆盖请求数 | 片段覆盖率 |
|---:|---|---:|---:|
| 0 | P | 4/4 | 100.0% |
| 1 | P | 4/4 | 100.0% |
| 2 | P | 4/4 | 100.0% |
| 3 | X | 4/4 | 100.0% |
| 4 | P | 4/4 | 100.0% |
| 5 | P | 4/4 | 100.0% |
| 6 | P | 4/4 | 100.0% |
| 7 | P | 4/4 | 100.0% |

#### 结构骨架

##### 片段 #0 · P · messages:start

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..14`; unit #0
- 字节数: 14 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:start
```

##### 片段 #1 · P · system

- 类型: P
- 来源: `$.messages[0].role`; role=`system`
- 位置: `bytes 0..6`; unit #1
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #2 · P · 你是研发助手，负责维护订单服务。 工作区信息更新时间：2026-

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 0..84`; unit #2
- 字节数: 84 B; 支持度: 4/4 (100%)

内容样本:

```text
你是研发助手，负责维护订单服务。
工作区信息更新时间：2026-
```

##### 片段 #3 · X · 11-29 10:12

- 类型: X (缺陷)
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 84..95`; unit #2
- 字节数: 11 B; 支持度: 4/4 (100%)

变体:

| 变体 | 次数 |
|---|---:|
| `11-30 18:26` | 1 |
| `11-29 10:12` | 1 |
| `11-27 16:05` | 1 |
| `12-01 08:41` | 1 |

关联缺陷:

- [`defect-811e48fb99579b1cbd554e2f`](#缺陷-defect-811e48fb99579b1cbd554e2f)

- 覆盖请求 4 / 4：`4a04e0a4f5cd…`、`56404b7c38fa…`、`98399377c425…`、`9e571cf9b30c…`

##### 片段 #4 · P · 。 先阅读仓库入口、接口契约与现有测试，再定位问题涉及的模块。保持公开接口兼容，复用项目已有组件，避免引入无关依赖。修改后运行对应的功能测试，解释行为变化以及尚未验证的边界。交付说明必须列出修

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 95..450`; unit #2
- 字节数: 355 B; 支持度: 4/4 (100%)

内容样本:

```text
。
先阅读仓库入口、接口契约与现有测试，再定位问题涉及的模块。保持公开接口兼容，复用项目已有组件，避免引入无关依赖。修改后运行对应的功能测试，解释行为变化以及尚未验证的边界。交付说明必须列出修改位置、验证结果与回滚方式，不得编造执行结果。
```

##### 片段 #5 · P · user

- 类型: P
- 来源: `$.messages[1].role`; role=`user`
- 位置: `bytes 0..4`; unit #3
- 字节数: 4 B; 支持度: 4/4 (100%)

内容样本:

```text
user
```

##### 片段 #6 · P · 请检查当前模块的错误处理。

- 类型: P
- 来源: `$.messages[1].content`; role=`user`
- 位置: `bytes 0..39`; unit #4
- 字节数: 39 B; 支持度: 4/4 (100%)

内容样本:

```text
请检查当前模块的错误处理。
```

##### 片段 #7 · P · messages:end

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..12`; unit #5
- 字节数: 12 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:end
```

[返回模板列表](#模板前缀树)

<a id="模板-819b1e7f1a698e96c15ff168d1c3d05fa5361fc410d050476c04333bd2a970da"></a>

### 模板 3

- 4 个成员请求；结构片段 8 个（P 7 / X 1）。

| 指标 | 数值 |
|---|---:|
| 稳定字节 | 404 B |
| 变体区字节 | 3 B |
| 变体总数 | 2 |
| 缺失变体 | 0 |
| 缺陷片段 | 1 |

#### 复用分布

| 区域 | 字节 | 占比 |
|---|---:|---:|
| 稳定前缀 | 404 B | 99.3% |
| 变体/缺失区 | 3 B | 0.7% |

首个分叉点之前累计稳定前缀 63 B。

首个分叉点在第 4 段「`七`」，4/4 个成员包含该片段（100%）。

#### 各片段覆盖率

| 片段序号 | 类型 | 覆盖请求数 | 片段覆盖率 |
|---:|---|---:|---:|
| 0 | P | 4/4 | 100.0% |
| 1 | P | 4/4 | 100.0% |
| 2 | P | 4/4 | 100.0% |
| 3 | X | 4/4 | 100.0% |
| 4 | P | 4/4 | 100.0% |
| 5 | P | 4/4 | 100.0% |
| 6 | P | 4/4 | 100.0% |
| 7 | P | 4/4 | 100.0% |

#### 结构骨架

##### 片段 #0 · P · messages:start

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..14`; unit #0
- 字节数: 14 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:start
```

##### 片段 #1 · P · system

- 类型: P
- 来源: `$.messages[0].role`; role=`system`
- 位置: `bytes 0..6`; unit #1
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #2 · P · 你是订单客服助手。 退货规则：

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 0..43`; unit #2
- 字节数: 43 B; 支持度: 4/4 (100%)

内容样本:

```text
你是订单客服助手。
退货规则：
```

##### 片段 #3 · X · 七

- 类型: X (缺陷)
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 43..46`; unit #2
- 字节数: 3 B; 支持度: 4/4 (100%)

变体:

| 变体 | 次数 |
|---|---:|
| `七` | 2 |
| `十五` | 0（未出现） |

关联缺陷:

- [`defect-3e38ec50184178a3e814dfc3`](#缺陷-defect-3e38ec50184178a3e814dfc3)

- 覆盖请求 4 / 4：`125253ed25a9…`、`5ee053562ba1…`、`ac82836883fd…`、`e5a18a10a184…`

##### 片段 #4 · P · 天内支持退货。 先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应转交人工审核，不得擅自承诺赔付。答复需要包含判断依据、所需材料和下一步操作，不暴露其他客户的信息

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 46..335`; unit #2
- 字节数: 289 B; 支持度: 4/4 (100%)

内容样本:

```text
天内支持退货。
先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应转交人工审核，不得擅自承诺赔付。答复需要包含判断依据、所需材料和下一步操作，不暴露其他客户的信息。
```

##### 片段 #5 · P · user

- 类型: P
- 来源: `$.messages[1].role`; role=`user`
- 位置: `bytes 0..4`; unit #3
- 字节数: 4 B; 支持度: 4/4 (100%)

内容样本:

```text
user
```

##### 片段 #6 · P · 这笔订单应如何申请退货？

- 类型: P
- 来源: `$.messages[1].content`; role=`user`
- 位置: `bytes 0..36`; unit #4
- 字节数: 36 B; 支持度: 4/4 (100%)

内容样本:

```text
这笔订单应如何申请退货？
```

##### 片段 #7 · P · messages:end

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..12`; unit #5
- 字节数: 12 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:end
```

[返回模板列表](#模板前缀树)

<a id="模板-a306e9442b5bf237a74498ea39dc1a0cf54438a7fd49cdcb225aa60711c496e4"></a>

### 模板 4

- 4 个成员请求；结构片段 8 个（P 7 / X 1）。

| 指标 | 数值 |
|---|---:|
| 稳定字节 | 345 B |
| 变体区字节 | 42 B |
| 变体总数 | 4 |
| 缺失变体 | 0 |
| 缺陷片段 | 1 |

#### 复用分布

| 区域 | 字节 | 占比 |
|---|---:|---:|
| 稳定前缀 | 345 B | 89.1% |
| 变体/缺失区 | 42 B | 10.9% |

首个分叉点之前累计稳定前缀 20 B。

首个分叉点在第 3 段「`{ "tier": "enterprise", "region": "east" }`」，4/4 个成员包含该片段（100%）。

#### 各片段覆盖率

| 片段序号 | 类型 | 覆盖请求数 | 片段覆盖率 |
|---:|---|---:|---:|
| 0 | P | 4/4 | 100.0% |
| 1 | P | 4/4 | 100.0% |
| 2 | X | 4/4 | 100.0% |
| 3 | P | 4/4 | 100.0% |
| 4 | P | 4/4 | 100.0% |
| 5 | P | 4/4 | 100.0% |
| 6 | P | 4/4 | 100.0% |
| 7 | P | 4/4 | 100.0% |

#### 结构骨架

##### 片段 #0 · P · messages:start

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..14`; unit #0
- 字节数: 14 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:start
```

##### 片段 #1 · P · system

- 类型: P
- 来源: `$.messages[0].role`; role=`system`
- 位置: `bytes 0..6`; unit #1
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #2 · X · { "tier": "enterprise", "region": "east" }

- 类型: X (缺陷)
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 0..42`; unit #2
- 字节数: 42 B; 支持度: 4/4 (100%)

变体:

| 变体 | 次数 |
|---|---:|
| `{ "tier": "enterprise", "region": "east" }` | 1（约） |
| `{"tier":"enterprise","region":"east"}` | 0（约）（未出现） |
| `{ "region": "east", "tier": "enterprise" }` | 0（约）（未出现） |
| `{"region":"east","tier":"enterprise"}` | 0（约）（未出现） |

关联缺陷:

- [`defect-4943324756b0dee1af960586`](#缺陷-defect-4943324756b0dee1af960586)

- 覆盖请求 4 / 4：`3a9f68eb3727…`、`5c62effc309b…`、`75f24f5c3283…`、`97b7401f5466…`

##### 片段 #3 · P · system

- 类型: P
- 来源: `$.messages[1].role`; role=`system`
- 位置: `bytes 0..6`; unit #3
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #4 · P · 先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应转交人工审核，不得擅自承诺赔付。答复需要包含判断依据、所需材料和下一步操作，不暴露其他客户的信息。

- 类型: P
- 来源: `$.messages[1].content`; role=`system`
- 位置: `bytes 0..267`; unit #4
- 字节数: 267 B; 支持度: 4/4 (100%)

内容样本:

```text
先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。遇到条款冲突应转交人工审核，不得擅自承诺赔付。答复需要包含判断依据、所需材料和下一步操作，不暴露其他客户的信息。
```

##### 片段 #5 · P · user

- 类型: P
- 来源: `$.messages[2].role`; role=`user`
- 位置: `bytes 0..4`; unit #5
- 字节数: 4 B; 支持度: 4/4 (100%)

内容样本:

```text
user
```

##### 片段 #6 · P · 说明当前账户的服务范围。

- 类型: P
- 来源: `$.messages[2].content`; role=`user`
- 位置: `bytes 0..36`; unit #6
- 字节数: 36 B; 支持度: 4/4 (100%)

内容样本:

```text
说明当前账户的服务范围。
```

##### 片段 #7 · P · messages:end

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..12`; unit #7
- 字节数: 12 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:end
```

[返回模板列表](#模板前缀树)

<a id="模板-bd12a6fcbefd4b114448f0e892e0eab34e48439588ab64d9a59b16b6443fe296"></a>

### 模板 5

- 4 个成员请求；结构片段 10 个（P 8 / X 2）。

| 指标 | 数值 |
|---|---:|
| 稳定字节 | 449 B |
| 变体区字节 | 471 B |
| 变体总数 | 4 |
| 缺失变体 | 0 |
| 缺陷片段 | 2 |

#### 复用分布

| 区域 | 字节 | 占比 |
|---|---:|---:|
| 稳定前缀 | 449 B | 48.8% |
| 变体/缺失区 | 471 B | 51.2% |

首个分叉点之前累计稳定前缀 11 B。

首个分叉点在第 2 段「`{"function":{"description":"按工单编号查询处理状态，返回负责人、进展…`」，4/4 个成员包含该片段（100%）。

#### 各片段覆盖率

| 片段序号 | 类型 | 覆盖请求数 | 片段覆盖率 |
|---:|---|---:|---:|
| 0 | P | 4/4 | 100.0% |
| 1 | X | 4/4 | 100.0% |
| 2 | X | 4/4 | 100.0% |
| 3 | P | 4/4 | 100.0% |
| 4 | P | 4/4 | 100.0% |
| 5 | P | 4/4 | 100.0% |
| 6 | P | 4/4 | 100.0% |
| 7 | P | 4/4 | 100.0% |
| 8 | P | 4/4 | 100.0% |
| 9 | P | 4/4 | 100.0% |

#### 结构骨架

##### 片段 #0 · P · tools:start

- 类型: P
- 来源: `$.tools`
- 位置: `bytes 0..11`; unit #0
- 字节数: 11 B; 支持度: 4/4 (100%)

内容样本:

```text
tools:start
```

##### 片段 #1 · X · {"function":{"description":"按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。","name":"lookup\_ticket","parameters":

- 类型: X (缺陷)
- 来源: `$.tools[0]`
- 位置: `bytes 0..234`; unit #1
- 字节数: 234 B; 支持度: 4/4 (100%)

变体:

| 变体 | 次数 |
|---|---:|
| `{"function":{"description":"按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。","name":"lookup_ticket","parameters":` | 2 |
| `{"function":{"description":"按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。","name":"search_documents","parameter` | 0（未出现） |

关联缺陷:

- [`defect-3b54ae102998810e37c34444`](#缺陷-defect-3b54ae102998810e37c34444)

- 覆盖请求 4 / 4：`4d997450e4f1…`、`8b20b05b2d8e…`、`990e64e8a769…`、`f39daabda792…`

##### 片段 #2 · X · {"function":{"description":"按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。","name":"search\_documents","parameter

- 类型: X (缺陷)
- 来源: `$.tools[1]`
- 位置: `bytes 0..237`; unit #2
- 字节数: 237 B; 支持度: 4/4 (100%)

变体:

| 变体 | 次数 |
|---|---:|
| `{"function":{"description":"按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。","name":"search_documents","parameter` | 2（约） |
| `{"function":{"description":"按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。","name":"lookup_ticket","parameters":` | 0（约）（未出现） |

关联缺陷:

- [`defect-3b54ae102998810e37c34444`](#缺陷-defect-3b54ae102998810e37c34444)

- 覆盖请求 4 / 4：`4d997450e4f1…`、`8b20b05b2d8e…`、`990e64e8a769…`、`f39daabda792…`

##### 片段 #3 · P · tools:end

- 类型: P
- 来源: `$.tools`
- 位置: `bytes 0..9`; unit #3
- 字节数: 9 B; 支持度: 4/4 (100%)

内容样本:

```text
tools:end
```

##### 片段 #4 · P · messages:start

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..14`; unit #4
- 字节数: 14 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:start
```

##### 片段 #5 · P · system

- 类型: P
- 来源: `$.messages[0].role`; role=`system`
- 位置: `bytes 0..6`; unit #5
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #6 · P · 回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别陈述依据；没有足够证据时说明缺失的信息。输出按结论、依据、待确认

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 0..348`; unit #6
- 字节数: 348 B; 支持度: 4/4 (100%)

内容样本:

```text
回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别陈述依据；没有足够证据时说明缺失的信息。输出按结论、依据、待确认事项排列，保留原文中的版本号与适用条件。
```

##### 片段 #7 · P · user

- 类型: P
- 来源: `$.messages[1].role`; role=`user`
- 位置: `bytes 0..4`; unit #7
- 字节数: 4 B; 支持度: 4/4 (100%)

内容样本:

```text
user
```

##### 片段 #8 · P · 查询发布审批工单及其关联文档。

- 类型: P
- 来源: `$.messages[1].content`; role=`user`
- 位置: `bytes 0..45`; unit #8
- 字节数: 45 B; 支持度: 4/4 (100%)

内容样本:

```text
查询发布审批工单及其关联文档。
```

##### 片段 #9 · P · messages:end

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..12`; unit #9
- 字节数: 12 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:end
```

[返回模板列表](#模板前缀树)

<a id="模板-fbda55dc615c9db9f10543451bb5779746072390adc228df39cd7fa9a72f4611"></a>

### 模板 6

- 4 个成员请求；结构片段 10 个（P 8 / X 2）。

| 指标 | 数值 |
|---|---:|
| 稳定字节 | 495 B |
| 变体区字节 | 83 B |
| 变体总数 | 4 |
| 缺失变体 | 1 |
| 缺陷片段 | 2 |

#### 复用分布

| 区域 | 字节 | 占比 |
|---|---:|---:|
| 稳定前缀 | 495 B | 85.6% |
| 变体/缺失区 | 83 B | 14.4% |

首个分叉点之前累计稳定前缀 89 B。

首个分叉点在第 4 段「`system`」，3/4 个成员包含该片段（75%）。

#### 各片段覆盖率

| 片段序号 | 类型 | 覆盖请求数 | 片段覆盖率 |
|---:|---|---:|---:|
| 0 | P | 4/4 | 100.0% |
| 1 | P | 4/4 | 100.0% |
| 2 | P | 4/4 | 100.0% |
| 3 | X | 3/4 | 75.0% |
| 4 | X | 3/4 | 75.0% |
| 5 | P | 4/4 | 100.0% |
| 6 | P | 4/4 | 100.0% |
| 7 | P | 4/4 | 100.0% |
| 8 | P | 4/4 | 100.0% |
| 9 | P | 4/4 | 100.0% |

#### 结构骨架

##### 片段 #0 · P · messages:start

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..14`; unit #0
- 字节数: 14 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:start
```

##### 片段 #1 · P · system

- 类型: P
- 来源: `$.messages[0].role`; role=`system`
- 位置: `bytes 0..6`; unit #1
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #2 · P · 你是团队研发助手，协助维护订单服务与发布流程。

- 类型: P
- 来源: `$.messages[0].content`; role=`system`
- 位置: `bytes 0..69`; unit #2
- 字节数: 69 B; 支持度: 4/4 (100%)

内容样本:

```text
你是团队研发助手，协助维护订单服务与发布流程。
```

##### 片段 #3 · X · system

- 类型: X (缺陷)
- 来源: `$.messages[1].role`; role=`system`
- 位置: `bytes 0..6`; unit #3
- 字节数: 6 B; 支持度: 3/4 (75%)

关联缺陷:

- [`defect-cf6303933ddedcf2d14d875a`](#缺陷-defect-cf6303933ddedcf2d14d875a)

- 覆盖请求 3 / 4：`184df10cfac1…`、`6270912541fe…`、`e9b9f9e55894…`
- 未覆盖请求 1：`ffe1f137d1cf…`

##### 片段 #4 · X · &lt;memory&gt;用户记忆：偏好先给结论，再列出操作步骤。&lt;/memory&gt;

- 类型: X (缺陷)
- 来源: `$.messages[1].content`; role=`system`
- 位置: `bytes 0..77`; unit #4
- 字节数: 77 B; 支持度: 3/4 (75%)

变体:

| 变体 | 次数 |
|---|---:|
| `<memory>用户记忆：偏好先给结论，再列出操作步骤。</memory>` | 1（约） |
| `此位置缺失` | 1 |
| `<memory>用户记忆：维护订单服务，发布前需要值班负责人审批。</memory>` | 0（约）（未出现） |
| `<memory>用户记忆：工作区使用中文文档，示例命令使用 Bash。</memory>` | 0（约）（未出现） |

关联缺陷:

- [`defect-cf6303933ddedcf2d14d875a`](#缺陷-defect-cf6303933ddedcf2d14d875a)

- 覆盖请求 3 / 4：`184df10cfac1…`、`6270912541fe…`、`e9b9f9e55894…`
- 未覆盖请求 1：`ffe1f137d1cf…`

##### 片段 #5 · P · system

- 类型: P
- 来源: `$.messages[2].role`; role=`system`
- 位置: `bytes 0..6`; unit #5
- 字节数: 6 B; 支持度: 4/4 (100%)

内容样本:

```text
system
```

##### 片段 #6 · P · 回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别陈述依据；没有足够证据时说明缺失的信息。输出按结论、依据、待确认

- 类型: P
- 来源: `$.messages[2].content`; role=`system`
- 位置: `bytes 0..348`; unit #6
- 字节数: 348 B; 支持度: 4/4 (100%)

内容样本:

```text
回答内部文档问题时，每个结论应注明文档标题与章节。只使用当前用户有权限访问的材料，不把推断当作已确认事实。多个来源互相矛盾时分别陈述依据；没有足够证据时说明缺失的信息。输出按结论、依据、待确认事项排列，保留原文中的版本号与适用条件。
```

##### 片段 #7 · P · user

- 类型: P
- 来源: `$.messages[3].role`; role=`user`
- 位置: `bytes 0..4`; unit #7
- 字节数: 4 B; 支持度: 4/4 (100%)

内容样本:

```text
user
```

##### 片段 #8 · P · 介绍生产发布的注意事项。

- 类型: P
- 来源: `$.messages[3].content`; role=`user`
- 位置: `bytes 0..36`; unit #8
- 字节数: 36 B; 支持度: 4/4 (100%)

内容样本:

```text
介绍生产发布的注意事项。
```

##### 片段 #9 · P · messages:end

- 类型: P
- 来源: `$.messages`
- 位置: `bytes 0..12`; unit #9
- 字节数: 12 B; 支持度: 4/4 (100%)

内容样本:

```text
messages:end
```

[返回模板列表](#模板前缀树)

