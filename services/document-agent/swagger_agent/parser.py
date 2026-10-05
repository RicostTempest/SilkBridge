"""Swagger 2.0 and OpenAPI 3.x deterministic parsing."""

from __future__ import annotations

import copy
import json
import re
from typing import Any, Iterable

from .models import (
    DictionaryItem,
    DocumentInfo,
    HTTP_METHODS,
    OperationDoc,
    OperationSummary,
    ParameterDoc,
    ResponseDoc,
)


CONSTRAINT_KEYS = {
    "minimum": ">=",
    "maximum": "<=",
    "minLength": "最小长度",
    "maxLength": "最大长度",
    "minItems": "最少项数",
    "maxItems": "最多项数",
    "pattern": "正则",
}


class DocumentParseError(ValueError):
    """Raised when selected interfaces or references are invalid."""


def read_info(document: dict[str, Any]) -> DocumentInfo:
    info = _as_dict(document.get("info"))
    specification = str(document.get("openapi") or document.get("swagger") or "unknown")
    return DocumentInfo(
        specification=specification,
        title=str(info.get("title") or "未命名 API"),
        version=str(info.get("version") or "未声明"),
    )


def discover_operations(document: dict[str, Any]) -> list[OperationSummary]:
    operations: list[OperationSummary] = []
    for path, method, operation, _ in _walk_operations(document):
        operations.append(OperationSummary(
            path=path,
            method=method.upper(),
            operationId=_text(operation.get("operationId")) or None,
            summary=_text(operation.get("summary") or operation.get("description")) or f"{method.upper()} {path}",
            tags=[str(tag) for tag in _as_list(operation.get("tags"))],
        ))
    return operations


def parse_selected_operations(
    document: dict[str, Any], selectors: Iterable[tuple[str, str]]
) -> list[OperationDoc]:
    available = {(path, method): (operation, path_item) for path, method, operation, path_item in _walk_operations(document)}
    selected: list[OperationDoc] = []
    missing: list[str] = []
    for path, method in selectors:
        key = (path, method.lower())
        value = available.get(key)
        if value is None:
            missing.append(f"{method.upper()} {path}")
            continue
        operation, path_item = value
        if "swagger" in document:
            selected.append(_parse_swagger2_operation(document, path, method.lower(), path_item, operation))
        else:
            selected.append(_parse_openapi3_operation(document, path, method.lower(), path_item, operation))
    if missing:
        raise DocumentParseError("interfaces not found in document: " + ", ".join(missing))
    return selected


def _walk_operations(document: dict[str, Any]):
    for path, raw_path_item in _as_dict(document.get("paths")).items():
        path_item = _as_dict(raw_path_item)
        for method, raw_operation in path_item.items():
            normalized_method = str(method).lower()
            if normalized_method in HTTP_METHODS and isinstance(raw_operation, dict):
                yield str(path), normalized_method, raw_operation, path_item


def _parse_openapi3_operation(
    document: dict[str, Any], path: str, method: str, path_item: dict[str, Any], operation: dict[str, Any]
) -> OperationDoc:
    parameters: list[ParameterDoc] = []
    for parameter in [*_as_list(path_item.get("parameters")), *_as_list(operation.get("parameters"))]:
        resolved = _resolve(document, parameter)
        if not isinstance(resolved, dict):
            continue
        schema = _resolve(document, resolved.get("schema"))
        parameters.append(_parameter_from_schema(
            document=document,
            name=_text(resolved.get("name")) or "未命名参数",
            location=_text(resolved.get("in")) or "unknown",
            required=bool(resolved.get("required")),
            description=_text(resolved.get("description")),
            schema=schema,
            example=resolved.get("example"),
        ))

    request_example = None
    content_type = None
    request_body = _resolve(document, operation.get("requestBody"))
    if isinstance(request_body, dict):
        content_type, media = _choose_media(request_body.get("content"))
        if media:
            schema = _resolve(document, media.get("schema"))
            parameters.extend(_flatten_schema(document, schema, "body", "body", bool(request_body.get("required"))))
            request_example = media.get("example")
            if request_example is None:
                request_example = _example_for_schema(document, schema)

    responses = _parse_openapi3_responses(document, operation)
    return _operation_doc(path, method, operation, content_type, parameters, responses, request_example)


def _parse_swagger2_operation(
    document: dict[str, Any], path: str, method: str, path_item: dict[str, Any], operation: dict[str, Any]
) -> OperationDoc:
    parameters: list[ParameterDoc] = []
    request_example = None
    consumes = _as_list(operation.get("consumes")) or _as_list(document.get("consumes"))
    content_type = str(consumes[0]) if consumes else None
    for parameter in [*_as_list(path_item.get("parameters")), *_as_list(operation.get("parameters"))]:
        resolved = _resolve(document, parameter)
        if not isinstance(resolved, dict):
            continue
        location = _text(resolved.get("in")) or "unknown"
        if location == "body":
            schema = _resolve(document, resolved.get("schema"))
            parameters.extend(_flatten_schema(document, schema, "body", "body", bool(resolved.get("required"))))
            request_example = resolved.get("x-example")
            if request_example is None:
                request_example = _example_for_schema(document, schema)
        else:
            schema = {key: value for key, value in resolved.items() if key in _schema_keys()}
            parameters.append(_parameter_from_schema(
                document=document,
                name=_text(resolved.get("name")) or "未命名参数",
                location=location,
                required=bool(resolved.get("required")),
                description=_text(resolved.get("description")),
                schema=schema,
                example=resolved.get("x-example"),
            ))
    responses = _parse_swagger2_responses(document, operation)
    return _operation_doc(path, method, operation, content_type, parameters, responses, request_example)


def _operation_doc(
    path: str,
    method: str,
    operation: dict[str, Any],
    content_type: str | None,
    parameters: list[ParameterDoc],
    responses: list[ResponseDoc],
    request_example: Any,
) -> OperationDoc:
    return OperationDoc(
        path=path,
        method=method.upper(),
        operation_id=_text(operation.get("operationId")) or None,
        summary=_text(operation.get("summary")) or f"{method.upper()} {path}",
        description=_text(operation.get("description")),
        tags=tuple(str(tag) for tag in _as_list(operation.get("tags"))),
        content_type=content_type,
        parameters=tuple(parameters),
        responses=tuple(responses),
        request_example=request_example,
    )


def _parse_openapi3_responses(document: dict[str, Any], operation: dict[str, Any]) -> list[ResponseDoc]:
    result: list[ResponseDoc] = []
    for status, raw_response in _as_dict(operation.get("responses")).items():
        response = _resolve(document, raw_response)
        if not isinstance(response, dict):
            continue
        _, media = _choose_media(response.get("content"))
        schema = _resolve(document, media.get("schema")) if media else {}
        fields = _flatten_schema(document, schema, "response", "body", False) if schema else []
        example = media.get("example") if media else None
        if example is None and schema:
            example = _example_for_schema(document, schema)
        result.append(ResponseDoc(str(status), _text(response.get("description")), tuple(fields), example))
    return result


def _parse_swagger2_responses(document: dict[str, Any], operation: dict[str, Any]) -> list[ResponseDoc]:
    result: list[ResponseDoc] = []
    for status, raw_response in _as_dict(operation.get("responses")).items():
        response = _resolve(document, raw_response)
        if not isinstance(response, dict):
            continue
        schema = _resolve(document, response.get("schema"))
        fields = _flatten_schema(document, schema, "response", "body", False) if schema else []
        examples = _as_dict(response.get("examples"))
        example = next(iter(examples.values()), None)
        if example is None and schema:
            example = _example_for_schema(document, schema)
        result.append(ResponseDoc(str(status), _text(response.get("description")), tuple(fields), example))
    return result


def _flatten_schema(
    document: dict[str, Any], raw_schema: Any, prefix: str, location: str, root_required: bool, depth: int = 0
) -> list[ParameterDoc]:
    if depth > 12:
        return []
    schema = _merge_all_of(document, _resolve(document, raw_schema))
    if not isinstance(schema, dict):
        return []
    if schema.get("type") == "array":
        return _flatten_schema(document, schema.get("items"), prefix + "[]", location, root_required, depth + 1)
    properties = _as_dict(schema.get("properties"))
    if not properties:
        return [_parameter_from_schema(document, prefix, location, root_required, _text(schema.get("description")), schema)]
    required_names = {str(name) for name in _as_list(schema.get("required"))}
    result: list[ParameterDoc] = []
    for name, raw_property in properties.items():
        property_schema = _merge_all_of(document, _resolve(document, raw_property))
        field_name = f"{prefix}.{name}"
        is_required = str(name) in required_names
        result.append(_parameter_from_schema(
            document, field_name, location, is_required, _text(_as_dict(property_schema).get("description")), property_schema
        ))
        resolved_property = _as_dict(property_schema)
        if resolved_property.get("type") == "array":
            item_schema = _resolve(document, resolved_property.get("items"))
            if _as_dict(item_schema).get("properties") or _as_dict(item_schema).get("allOf") or _as_dict(item_schema).get("$ref"):
                result.extend(_flatten_schema(document, item_schema, field_name + "[]", location, is_required, depth + 1))
        elif resolved_property.get("properties") or resolved_property.get("allOf"):
            result.extend(_flatten_schema(document, resolved_property, field_name, location, is_required, depth + 1))
    return result


def _parameter_from_schema(
    document: dict[str, Any], name: str, location: str, required: bool, description: str, schema: Any, example: Any = None
) -> ParameterDoc:
    resolved = _merge_all_of(document, _resolve(document, schema))
    schema_map = _as_dict(resolved)
    if example is None:
        example = schema_map.get("example", schema_map.get("default"))
    constraints = []
    for key, label in CONSTRAINT_KEYS.items():
        if key in schema_map:
            constraints.append(f"{label} {schema_map[key]}")
    if schema_map.get("format"):
        constraints.append(f"格式 {schema_map['format']}")
    if schema_map.get("uniqueItems") is True:
        constraints.append("元素不可重复")
    dictionary = _dictionary_items(schema_map, description)
    return ParameterDoc(
        name=name,
        location=location,
        type_name=_type_name(document, schema_map),
        required=required,
        description=description,
        example=example,
        constraints=tuple(constraints),
        dictionary=tuple(dictionary),
    )


def _dictionary_items(schema: dict[str, Any], description: str) -> list[DictionaryItem]:
    enum_values = _as_list(schema.get("enum"))
    enum_labels = _as_list(schema.get("x-enum-descriptions")) or _as_list(schema.get("x-enumNames"))
    inferred = _labels_from_description(description)
    result: list[DictionaryItem] = []
    for index, value in enumerate(enum_values):
        label = str(enum_labels[index]) if index < len(enum_labels) else inferred.get(str(value))
        result.append(DictionaryItem(value=value, label=label))
    if not result and inferred:
        result.extend(DictionaryItem(value=value, label=label) for value, label in inferred.items())
    return result


def _labels_from_description(description: str) -> dict[str, str]:
    result: dict[str, str] = {}
    for value, label in re.findall(r"(?:^|[，,；;、\s])([\w.-]+)\s*[-:=：]\s*([^，,；;、]+)", description):
        clean_label = label.strip()
        if clean_label:
            result[value.strip()] = clean_label
    return result


def _example_for_schema(document: dict[str, Any], raw_schema: Any, depth: int = 0) -> Any:
    if depth > 8:
        return None
    schema = _merge_all_of(document, _resolve(document, raw_schema))
    if not isinstance(schema, dict):
        return None
    for key in ("example", "default"):
        if key in schema:
            return copy.deepcopy(schema[key])
    enum_values = _as_list(schema.get("enum"))
    if enum_values:
        return copy.deepcopy(enum_values[0])
    schema_type = schema.get("type")
    if schema_type == "object" or schema.get("properties"):
        return {name: _example_for_schema(document, child, depth + 1) for name, child in _as_dict(schema.get("properties")).items()}
    if schema_type == "array":
        return [_example_for_schema(document, schema.get("items"), depth + 1)]
    if schema_type in {"integer", "number"}:
        return 0
    if schema_type == "boolean":
        return False
    if schema.get("format") == "date-time":
        return "2026-01-01T00:00:00Z"
    if schema.get("format") == "date":
        return "2026-01-01"
    return "string"


def _merge_all_of(document: dict[str, Any], raw_schema: Any) -> Any:
    schema = _resolve(document, raw_schema)
    if not isinstance(schema, dict) or not isinstance(schema.get("allOf"), list):
        return schema
    merged: dict[str, Any] = {key: copy.deepcopy(value) for key, value in schema.items() if key != "allOf"}
    properties: dict[str, Any] = _as_dict(merged.get("properties")).copy()
    required = [str(value) for value in _as_list(merged.get("required"))]
    for part in schema["allOf"]:
        resolved_part = _merge_all_of(document, part)
        if not isinstance(resolved_part, dict):
            continue
        properties.update(_as_dict(resolved_part.get("properties")))
        required.extend(str(value) for value in _as_list(resolved_part.get("required")) if str(value) not in required)
        for key, value in resolved_part.items():
            if key not in {"properties", "required"}:
                merged.setdefault(key, copy.deepcopy(value))
    if properties:
        merged["properties"] = properties
        merged.setdefault("type", "object")
    if required:
        merged["required"] = required
    return merged


def _resolve(document: dict[str, Any], value: Any) -> Any:
    if not isinstance(value, dict) or "$ref" not in value:
        return value
    reference = value.get("$ref")
    if not isinstance(reference, str) or not reference.startswith("#/"):
        return value
    current: Any = document
    try:
        for token in reference[2:].split("/"):
            key = token.replace("~1", "/").replace("~0", "~")
            current = current[key]
    except (KeyError, TypeError):
        return value
    if isinstance(current, dict):
        merged = copy.deepcopy(current)
        merged.update({key: copy.deepcopy(item) for key, item in value.items() if key != "$ref"})
        return merged
    return current


def _choose_media(raw_content: Any) -> tuple[str | None, dict[str, Any]]:
    content = _as_dict(raw_content)
    if not content:
        return None, {}
    for preferred in ("application/json", "application/*+json"):
        if preferred in content:
            return preferred, _as_dict(content[preferred])
    media_type, media = next(iter(content.items()))
    return str(media_type), _as_dict(media)


def _type_name(document: dict[str, Any], schema: dict[str, Any]) -> str:
    schema_type = str(schema.get("type") or ("object" if schema.get("properties") else "unknown"))
    if schema_type == "array":
        item_schema = _merge_all_of(document, _resolve(document, schema.get("items")))
        return f"Array<{_type_name(document, _as_dict(item_schema))}>"
    schema_format = schema.get("format")
    return f"{schema_type}({schema_format})" if schema_format else schema_type


def _schema_keys() -> set[str]:
    return {
        "type", "format", "items", "enum", "default", "example", "minimum", "maximum",
        "minLength", "maxLength", "minItems", "maxItems", "pattern", "uniqueItems",
        "x-enum-descriptions", "x-enumNames",
    }


def json_example(value: Any) -> str:
    return json.dumps(value, ensure_ascii=False, indent=2)


def _as_dict(value: Any) -> dict[str, Any]:
    return value if isinstance(value, dict) else {}


def _as_list(value: Any) -> list[Any]:
    return value if isinstance(value, list) else []


def _text(value: Any) -> str:
    return str(value).strip() if value is not None else ""
