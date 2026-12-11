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
        self.previous_inputs = {}

    @staticmethod
    def message(content, role="system"):
        return {"role": role, "content": content}

    def add(self, component, messages, *, tools=None, session=None, usage=None):
        payload = {"model": "demo-model", "messages": messages}
        if tools is not None:
            payload["tools"] = tools
        session_key = session or component
        # 示例 token 按输入字节折算；同会话公共前缀用于合成缓存量。
        input_bytes = "\n".join(
            json.dumps(item, ensure_ascii=False, separators=(",", ":"))
            for item in [*(tools or []), *messages]
        ).encode("utf-8")
        previous = self.previous_inputs.get(session_key, b"")
        common_bytes = 0
        for left, right in zip(previous, input_bytes):
            if left != right:
                break
            common_bytes += 1
        self.previous_inputs[session_key] = input_bytes
        response = "已核对上下文，以下给出结论、依据和下一步操作。"
        payload["_actrail_response_usage"] = {
            **(usage or {}),
            "prompt_tokens": (len(input_bytes) + 3) // 4,
            "cached_tokens": (common_bytes + 3) // 4,
            "completion_tokens": (len(response.encode("utf-8")) + 3) // 4,
        }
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

    def updated_time(self):
        # 更新时间插在固定工程规则之前，每次刷新都会改变模型可见前部。
        for updated_at in ["2026-11-27 16:05", "2026-11-29 10:12",
                           "2026-11-30 18:26", "2026-12-01 08:41"]:
            self.add("coding-time", [self.message(
                f"你是研发助手，负责维护订单服务。\n工作区信息更新时间：{updated_at}。\n{self.ENGINEERING}"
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

    def memory(self):
        # 用户记忆随会话加载，在固定执行规则之前插入动态上下文。
        for memory in [None, "用户记忆：偏好先给结论，再列出操作步骤。",
                       "用户记忆：维护订单服务，发布前需要值班负责人审批。",
                       "用户记忆：工作区使用中文文档，示例命令使用 Bash。"]:
            messages = [self.message("你是团队研发助手，协助维护订单服务与发布流程。")]
            if memory is not None:
                messages.append(self.message(f"<memory>{memory}</memory>"))
            messages += [self.message(self.RETRIEVAL), self.message("介绍生产发布的注意事项。", "user")]
            self.add("user-memory", messages)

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
                "ttft_ms": [180, 55, 50, 48, 210, 60, 55][i],
                "total_ms": 850 + i * 30,
            })
        for n in range(1, 5):
            self.add("incident-assistant", history[:n], session="incident-append-only")

    def long_context(self):
        # 长期规则和操作手册之间插入动态日期，展示共享上下文首尾省略。
        introduction = "你是生产发布审核助手，依据以下团队规则审查变更。\n"
        rules = [
            "变更必须关联需求编号、负责人、影响服务和预计发布窗口。",
            "数据库迁移需要同时说明旧版本兼容策略和回滚步骤。",
            "涉及支付链路时，先核对幂等键、重试上限和超时设置。",
            "发布前检查告警基线，确认错误率和延迟没有异常波动。",
            "流量按小比例逐步切换，每一步记录观察时间和验收结果。",
            "配置变更须明确默认值、覆盖范围以及配置生效方式。",
            "所有操作记录保留执行人、时间和关联工单，便于复盘。",
            "审核结论应区分已验证事项和待处理事项，并指明负责人。",
        ]
        prefix = introduction + "\n".join(rules) + "\n团队规则结束。\n"
        suffix = "\n发布操作手册：\n" + "\n".join([
            "第一步：检查构建产物、版本号与审批记录是否一致。",
            "第二步：确认备份完成，并在隔离环境验证恢复步骤。",
            "第三步：选择一台实例部署，执行登录、下单和退款检查。",
            "第四步：观察日志中的错误类型，核对新旧版本指标差异。",
            "第五步：逐批扩大流量，每批完成后确认业务指标正常。",
            "第六步：若错误率超出阈值，暂停扩容并执行预定回滚。",
            "第七步：记录最终版本、部署范围和遗留问题处理计划。",
            "第八步：通知值班人员接手观察，并归档本次发布记录。",
        ]) + "\n操作手册结束。"
        for date in ["2026-10-08", "2026-11-19", "2026-12-01", "2026-09-23"]:
            self.add("release-long-context", [self.message(
                prefix + f"本次审核日期：{date}" + suffix
            ), self.message("请审核订单服务的连接池配置变更。", "user")])

    def write(self):
        self.updated_time()
        self.policy()
        self.representation()
        self.memory()
        self.tools()
        self.sessions()
        self.long_context()
        destination = Path(__file__).with_name("requests.ndjson")
        destination.write_text("".join(json.dumps(record, ensure_ascii=False) + "\n"
                                       for record in self.records), encoding="utf-8")
        print(f"{destination}: {len(self.records)} records")


if __name__ == "__main__":
    DiagnosticCase().write()
