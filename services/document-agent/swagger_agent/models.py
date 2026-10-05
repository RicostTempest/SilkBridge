"""Public API and internal document models."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Literal

from pydantic import BaseModel, ConfigDict, Field, field_validator


HTTP_METHODS = {"get", "post", "put", "delete", "patch", "head", "options", "trace"}


class StrictModel(BaseModel):
    """Reject misspelled input fields at the service boundary."""

    model_config = ConfigDict(extra="forbid")


class DiscoverRequest(StrictModel):
    swagger_url: str = Field(alias="swaggerUrl", min_length=1)


class OperationSelector(StrictModel):
    path: str = Field(min_length=1)
    method: str = Field(min_length=1)

    @field_validator("method")
    @classmethod
    def normalize_method(cls, value: str) -> str:
        method = value.strip().lower()
        if method not in HTTP_METHODS:
            raise ValueError(f"unsupported HTTP method: {value}")
        return method


class GenerateRequest(StrictModel):
    swagger_url: str = Field(alias="swaggerUrl", min_length=1)
    interfaces: list[OperationSelector] = Field(min_length=1)
    title: str | None = Field(default=None, max_length=200)


class OperationSummary(BaseModel):
    path: str
    method: str
    operation_id: str | None = Field(alias="operationId")
    summary: str
    tags: list[str]


class DiscoverResponse(BaseModel):
    source_url: str = Field(alias="sourceUrl")
    specification: str
    title: str
    version: str
    total: int
    interfaces: list[OperationSummary]


class ValidationIssueModel(BaseModel):
    severity: Literal["ERROR", "WARNING", "INFO"]
    code: str
    location: str
    message: str


class QualitySummary(BaseModel):
    errors: int
    warnings: int
    infos: int
    issues: list[ValidationIssueModel]


class GenerateResponse(BaseModel):
    run_id: str = Field(alias="runId")
    source_url: str = Field(alias="sourceUrl")
    selected_count: int = Field(alias="selectedCount")
    markdown: str
    quality: QualitySummary
    workflow: list[str]


@dataclass(frozen=True)
class DictionaryItem:
    value: Any
    label: str | None


@dataclass(frozen=True)
class ParameterDoc:
    name: str
    location: str
    type_name: str
    required: bool
    description: str
    example: Any = None
    constraints: tuple[str, ...] = ()
    dictionary: tuple[DictionaryItem, ...] = ()


@dataclass(frozen=True)
class ResponseDoc:
    status_code: str
    description: str
    fields: tuple[ParameterDoc, ...] = ()
    example: Any = None


@dataclass(frozen=True)
class OperationDoc:
    path: str
    method: str
    operation_id: str | None
    summary: str
    description: str
    tags: tuple[str, ...]
    content_type: str | None
    parameters: tuple[ParameterDoc, ...]
    responses: tuple[ResponseDoc, ...]
    request_example: Any = None


@dataclass(frozen=True)
class DocumentInfo:
    specification: str
    title: str
    version: str


@dataclass(frozen=True)
class ValidationIssue:
    severity: Literal["ERROR", "WARNING", "INFO"]
    code: str
    location: str
    message: str


@dataclass
class GenerationContext:
    source_url: str
    document: dict[str, Any]
    info: DocumentInfo
    operations: list[OperationDoc] = field(default_factory=list)
    issues: list[ValidationIssue] = field(default_factory=list)
    markdown: str = ""
