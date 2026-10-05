"""Deterministic documentation completeness checks."""

from __future__ import annotations

from collections import Counter

from .models import DocumentInfo, OperationDoc, ValidationIssue


def validate_document(info: DocumentInfo, operations: list[OperationDoc]) -> list[ValidationIssue]:
    """Validate only the explicitly selected operations."""
    issues: list[ValidationIssue] = []
    if info.title == "未命名 API":
        issues.append(_issue("WARNING", "DOC_TITLE_MISSING", "info.title", "Swagger 未提供文档标题"))
    if info.version == "未声明":
        issues.append(_issue("WARNING", "DOC_VERSION_MISSING", "info.version", "Swagger 未提供文档版本"))

    operation_ids = [operation.operation_id for operation in operations if operation.operation_id]
    duplicate_ids = {value for value, count in Counter(operation_ids).items() if count > 1}
    for operation in operations:
        location = f"{operation.method} {operation.path}"
        if operation.operation_id in duplicate_ids:
            issues.append(_issue("ERROR", "OPERATION_ID_DUPLICATE", location, f"operationId 重复: {operation.operation_id}"))
        if not operation.description:
            issues.append(_issue("INFO", "OPERATION_DESCRIPTION_MISSING", location, "接口未提供详细说明"))
        if not operation.responses:
            issues.append(_issue("ERROR", "RESPONSES_MISSING", location, "接口未声明任何响应"))
        elif not any(response.status_code.startswith("2") for response in operation.responses):
            issues.append(_issue("WARNING", "SUCCESS_RESPONSE_MISSING", location, "接口未声明 2xx 成功响应"))
        for parameter in operation.parameters:
            parameter_location = f"{location}::{parameter.name}"
            if parameter.type_name == "unknown":
                issues.append(_issue("ERROR", "PARAMETER_TYPE_MISSING", parameter_location, "参数未声明类型"))
            if not parameter.description:
                issues.append(_issue("WARNING", "PARAMETER_DESCRIPTION_MISSING", parameter_location, "参数未提供说明"))
            if parameter.dictionary and any(item.label is None for item in parameter.dictionary):
                issues.append(_issue("WARNING", "DICTIONARY_LABEL_MISSING", parameter_location, "枚举值缺少字典含义"))
        for response in operation.responses:
            response_location = f"{location}::response[{response.status_code}]"
            if not response.description:
                issues.append(_issue("WARNING", "RESPONSE_DESCRIPTION_MISSING", response_location, "响应未提供说明"))
            for field in response.fields:
                if not field.description:
                    issues.append(_issue(
                        "WARNING", "RESPONSE_FIELD_DESCRIPTION_MISSING", f"{response_location}::{field.name}", "响应字段未提供说明"
                    ))
    return issues


def review_rendered_document(markdown: str, operations: list[OperationDoc]) -> list[ValidationIssue]:
    """Confirm that every selected operation and its required fields reached Markdown."""
    issues: list[ValidationIssue] = []
    for operation in operations:
        location = f"{operation.method} {operation.path}"
        if operation.path not in markdown or operation.method not in markdown:
            issues.append(_issue("ERROR", "RENDERED_OPERATION_MISSING", location, "生成文档缺少所选接口"))
        for parameter in operation.parameters:
            if parameter.required and f"`{parameter.name}`" not in markdown:
                issues.append(_issue("ERROR", "RENDERED_REQUIRED_FIELD_MISSING", location, f"生成文档缺少必填字段 {parameter.name}"))
    return issues


def _issue(severity: str, code: str, location: str, message: str) -> ValidationIssue:
    return ValidationIssue(severity=severity, code=code, location=location, message=message)  # type: ignore[arg-type]
