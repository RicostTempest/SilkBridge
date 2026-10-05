"""Fixed Markdown template renderer."""

from __future__ import annotations

from typing import Any

from .models import DocumentInfo, OperationDoc, ParameterDoc, ValidationIssue
from .parser import json_example


def render_markdown(
    title: str | None, info: DocumentInfo, source_url: str, operations: list[OperationDoc], issues: list[ValidationIssue]
) -> str:
    """Render selected operations only using the agreed integration-document structure."""
    document_title = title.strip() if title and title.strip() else f"{info.title}前端联调文档"
    lines = [
        f"# {document_title}",
        "",
        "## 1. 文档说明",
        "",
        f"本文档根据 `{source_url}` 自动生成，仅包含本次选择的 {len(operations)} 个接口。",
        "",
        f"- 规范版本：`{info.specification}`",
        f"- API 版本：`{info.version}`",
        "- 必填性以 Swagger/OpenAPI 的 `required` 声明为准。",
        "- 字典优先取 `enum` 和枚举扩展；缺少含义的枚举会进入完整性报告。",
        "",
    ]
    for index, operation in enumerate(operations, start=2):
        lines.extend(_render_operation(index, operation))
    lines.extend(_render_quality(len(operations) + 2, issues))
    return "\n".join(lines).rstrip() + "\n"


def _render_operation(index: int, operation: OperationDoc) -> list[str]:
    lines = [
        f"## {index}. {operation.summary}",
        "",
        f"### {index}.1 接口地址",
        "",
        "```text",
        f"{operation.method} {operation.path}",
        "```",
        "",
        f"### {index}.2 请求方式",
        "",
        f"- Method：`{operation.method}`",
        f"- Content-Type：`{operation.content_type or '未声明'}`",
        f"- operationId：`{operation.operation_id or '未声明'}`",
        "",
        f"### {index}.3 入参",
        "",
    ]
    lines.extend(_parameter_table(operation.parameters))
    lines.extend(["", f"### {index}.4 校验规则", ""])
    rules = _validation_rules(operation.parameters)
    lines.extend([f"- {rule}" for rule in rules] or ["- Swagger 未声明额外字段约束。"])
    lines.extend(["", f"### {index}.5 字典说明", ""])
    dictionaries = [parameter for parameter in operation.parameters if parameter.dictionary]
    if dictionaries:
        for parameter in dictionaries:
            values = "；".join(
                f"`{item.value}`：{item.label or '含义待补充'}" for item in parameter.dictionary
            )
            lines.append(f"- `{parameter.name}`：{values}")
    else:
        lines.append("- 本接口未识别到字典字段。")
    lines.extend(["", f"### {index}.6 请求示例", ""])
    if operation.request_example is not None:
        lines.extend(["```json", json_example(operation.request_example), "```"])
    else:
        lines.append("未提供请求体示例。")
    lines.extend(["", f"### {index}.7 返回说明", ""])
    if not operation.responses:
        lines.append("Swagger 未声明响应。")
    for response in operation.responses:
        lines.extend([
            f"#### HTTP {response.status_code}",
            "",
            response.description or "未提供响应说明。",
            "",
        ])
        if response.fields:
            lines.extend(_parameter_table(response.fields, include_location=False))
            lines.append("")
        if response.example is not None:
            lines.extend(["```json", json_example(response.example), "```", ""])
    return lines


def _parameter_table(parameters: tuple[ParameterDoc, ...], include_location: bool = True) -> list[str]:
    if not parameters:
        return ["无参数。"]
    if include_location:
        lines = ["| 字段 | 位置 | 类型 | 必填 | 说明 | 示例 |", "|---|---|---|---:|---|---|"]
    else:
        lines = ["| 字段 | 类型 | 必填 | 说明 | 示例 |", "|---|---|---:|---|---|"]
    for parameter in parameters:
        values = [
            f"`{_escape(parameter.name)}`",
            f"`{_escape(parameter.type_name)}`",
            "是" if parameter.required else "否",
            _escape(parameter.description or "待补充"),
            _inline(parameter.example),
        ]
        if include_location:
            values.insert(1, f"`{_escape(parameter.location)}`")
        lines.append("| " + " | ".join(values) + " |")
    return lines


def _validation_rules(parameters: tuple[ParameterDoc, ...]) -> list[str]:
    rules: list[str] = []
    required = [f"`{parameter.name}`" for parameter in parameters if parameter.required]
    if required:
        rules.append("必填字段：" + "、".join(required) + "。")
    for parameter in parameters:
        if parameter.constraints:
            rules.append(f"`{parameter.name}`：" + "；".join(parameter.constraints) + "。")
        if parameter.dictionary:
            allowed = "、".join(f"`{item.value}`" for item in parameter.dictionary)
            rules.append(f"`{parameter.name}` 只允许：{allowed}。")
    return rules


def _render_quality(section: int, issues: list[ValidationIssue]) -> list[str]:
    errors = sum(issue.severity == "ERROR" for issue in issues)
    warnings = sum(issue.severity == "WARNING" for issue in issues)
    infos = sum(issue.severity == "INFO" for issue in issues)
    lines = [
        f"## {section}. 文档完整性报告",
        "",
        f"- 错误：{errors}",
        f"- 警告：{warnings}",
        f"- 提示：{infos}",
        "",
    ]
    if not issues:
        lines.append("本次选择的接口未发现文档完整性问题。")
        return lines
    lines.extend([
        "| 级别 | 规则 | 位置 | 问题 |",
        "|---|---|---|---|",
    ])
    for issue in issues:
        lines.append(
            f"| {issue.severity} | `{_escape(issue.code)}` | `{_escape(issue.location)}` | {_escape(issue.message)} |"
        )
    return lines


def _inline(value: Any) -> str:
    if value is None:
        return "-"
    if isinstance(value, (dict, list)):
        return f"`{_escape(json_example(value).replace(chr(10), ' '))}`"
    if isinstance(value, bool):
        return f"`{str(value).lower()}`"
    return f"`{_escape(str(value))}`"


def _escape(value: str) -> str:
    return value.replace("|", "\\|").replace("\n", " ")
