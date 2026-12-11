#!/usr/bin/env python3
"""构造一份综合诊断示例语料，覆盖结构缺陷和会话观测。"""

import json
from pathlib import Path


class DiagnosticCase:
    """按请求类别保留比较边界，将全部诊断证据写入同一份请求文件。"""

    ENGINEERING = (
        "先阅读仓库入口、接口契约与现有测试，再定位问题涉及的模块。"
        "保持公开接口兼容，复用项目已有组件，避免引入无关依赖。"
        "修改后运行对应的功能测试，解释行为变化以及尚未验证的边界。"
        "交付说明必须列出修改位置、验证结果与回滚方式，不得编造执行结果。"
    )
    SUPPORT = (
        "先核对订单状态和商品类型，再解释适用条款。退款金额以订单实付为准。"
        "遇到条款冲突应转交人工审核，不得擅自承诺赔付。"
        "答复需要包含判断依据、所需材料和下一步操作，不暴露其他客户的信息。"
    )
    RETRIEVAL = (
        "回答内部文档问题时，每个结论应注明文档标题与章节。"
        "只使用当前用户有权限访问的材料，不把推断当作已确认事实。"
        "多个来源互相矛盾时分别陈述依据；没有足够证据时说明缺失的信息。"
        "输出按结论、依据、待确认事项排列，保留原文中的版本号与适用条件。"
    )

    def __init__(self):
        self.records = []

    @staticmethod
    def message(content, role="system"):
        return {"role": role, "content": content}

    def add(self, component, messages, *, tools=None, session=None, usage=None):
        payload = {"model": "demo-model", "messages": messages}
        if tools is not None:
            payload["tools"] = tools
        if usage is not None:
            payload["_actrail_response_usage"] = usage
        self.records.append({
            "captured_at": f"2026-12-01T09:00:{len(self.records):02d}Z",
            "source": f"synthetic-example/{component}",
            "session_key": session or component,
            "comparison": {
                "endpoint_key": "demo-gateway/chat/completions",
                "agent_key": component,
                "kv_namespace": "synthetic-demo",
            },
            "payload": payload,
        })

    def workspace(self):
        # 工作区名提前出现，阻断后续稳定工程规范。
        for workspace in ["billing-api", "search-service", "inventory-worker", "auth-gateway"]:
            self.add("coding-workspace", [self.message(
                f"你是研发助手。\n当前工作区：{workspace}\n{self.ENGINEERING}"
            ), self.message("请检查当前模块的错误处理。", "user")])

    def policy(self):
        # 两个实例版本交替服务同一会话，后续客服规范完全一致。
        for version in ["七天内支持退货。", "十五天内支持退货。"] * 2:
            self.add("support-policy", [self.message(
                f"你是订单客服助手。\n退货规则：{version}\n{self.SUPPORT}"
            ), self.message("这笔订单应如何申请退货？", "user")])

    def representation(self):
        # JSON 位于模型可见的字符串中，键序和空白变化不改变对象值。
        for visible in [
            '{"region":"east","tier":"enterprise"}',
            '{ "tier": "enterprise", "region": "east" }',
            '{\n  "region": "east", "tier": "enterprise"\n}',
            '{"tier":"enterprise","region":"east"}',
        ]:
            self.add("account-context", [self.message(visible),
                self.message(self.SUPPORT), self.message("说明当前账户的服务范围。", "user")])

    def retrieval(self):
        # 检索分支有时插入片段，形成同一区域的插入缺失与内容变化事实。
        for snippet in [None, "检索结果：发布窗口为每周三晚间。",
                        "检索结果：紧急修复需由值班负责人审批。", "检索结果：回滚前应确认数据库兼容性。"]:
            messages = [] if snippet is None else [self.message(snippet)]
            messages += [self.message(self.RETRIEVAL), self.message("介绍生产发布的注意事项。", "user")]
            self.add("knowledge-search", messages)

    def tools(self):
        # 工具身份不变，注册顺序漂移阻断工具之后的提示词。
        registry = [{"type": "function", "function": {
            "name": name, "description": description,
            "parameters": {"type": "object", "properties": {"query": {"type": "string"}}},
        }} for name, description in [
            ("search_documents", "按关键词检索用户有权限访问的内部文档，返回标题、段落和来源。"),
            ("lookup_ticket", "按工单编号查询处理状态，返回负责人、进展和最近一次更新时间。"),
        ]]
        for reverse in [False, True, False, True]:
            self.add("tool-router", [self.message(self.RETRIEVAL),
                self.message("查询发布审批工单及其关联文档。", "user")],
                tools=list(reversed(registry)) if reverse else registry)

    def sessions(self):
        # 上下文压缩在第5轮替换历史；正常会话始终追加，作为报告对照。
        history = [self.message(text, role) for role, text in [
            ("user", "请排查订单服务偶发的超时，先查看最近一小时的请求。"),
            ("assistant", "已定位到支付回调队列积压，需要检查下游响应。"),
            ("user", "下游接口的错误率没有升高，请继续检查线程池。"),
            ("assistant", "线程池等待时间上升，建议核对并发配置和连接池容量。"),
        ]]
        compacted = [self.message("排障摘要：订单超时与线程池等待相关，下游错误率正常。", "user"),
                     self.message("请比较高峰和低峰时段的连接池使用量。", "user"),
                     self.message("高峰连接池使用量达到上限，准备检查等待队列。", "assistant"),
                     self.message("给出下一步需要采集的指标。", "user")]
        turns = [history[:n] for n in range(1, 5)] + [compacted[:n] for n in range(2, 5)]
        for i, messages in enumerate(turns):
            # 演示上报指标路径；所有数值均为合成值，不代表线上测量。
            self.add("incident-assistant", messages, session="incident-refresh", usage={
                "prompt_tokens": 100 + i * 20, "cached_tokens": [0, 80, 100, 120, 0, 140, 160][i],
                "completion_tokens": 24, "ttft_ms": [180, 55, 50, 48, 210, 60, 55][i],
                "total_ms": 850 + i * 30,
            })
        for n in range(1, 5):
            self.add("incident-assistant", history[:n], session="incident-append-only")

    def write(self):
        self.workspace()
        self.policy()
        self.representation()
        self.retrieval()
        self.tools()
        self.sessions()
        destination = Path(__file__).with_name("requests.ndjson")
        destination.write_text("".join(json.dumps(record, ensure_ascii=False) + "\n"
                                       for record in self.records), encoding="utf-8")
        print(f"{destination}: {len(self.records)} records")


if __name__ == "__main__":
    DiagnosticCase().write()
