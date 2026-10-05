"""FastAPI boundary for discovery and partial document generation."""

from __future__ import annotations

from collections import Counter
from uuid import uuid4

from fastapi import FastAPI, HTTPException
from fastapi.responses import JSONResponse

from .config import Settings
from .fetcher import DocumentFetchError, fetch_document, validate_source_url
from .models import (
    DiscoverRequest,
    DiscoverResponse,
    GenerateRequest,
    GenerateResponse,
    QualitySummary,
    ValidationIssueModel,
)
from .parser import DocumentParseError, discover_operations, read_info
from .workflow import create_generation_graph


settings = Settings.from_env()
generation_graph = create_generation_graph(settings)
app = FastAPI(title="Swagger Markdown Agent", version="0.1.0")


@app.get("/health")
def health() -> dict[str, bool]:
    """Return a dependency-free liveness response."""
    return {"ok": True}


@app.post("/api/v1/interfaces/discover", response_model=DiscoverResponse, response_model_by_alias=True)
def discover(request: DiscoverRequest) -> DiscoverResponse:
    """List interfaces from one complete Swagger/OpenAPI URL."""
    try:
        source_url = validate_source_url(request.swagger_url)
        document = fetch_document(source_url, settings.fetch_timeout_seconds, settings.max_document_bytes)
        info = read_info(document)
        interfaces = discover_operations(document)
        return DiscoverResponse(
            sourceUrl=source_url,
            specification=info.specification,
            title=info.title,
            version=info.version,
            total=len(interfaces),
            interfaces=interfaces,
        )
    except (DocumentFetchError, DocumentParseError) as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc


@app.post("/api/v1/documents/generate", response_model=GenerateResponse, response_model_by_alias=True)
def generate(request: GenerateRequest) -> GenerateResponse:
    """Generate Markdown for explicitly selected interfaces only."""
    if len(request.interfaces) > settings.max_selected_operations:
        raise HTTPException(
            status_code=422,
            detail=f"at most {settings.max_selected_operations} interfaces can be generated at once",
        )
    selectors = [(item.path, item.method) for item in request.interfaces]
    if len(set(selectors)) != len(selectors):
        raise HTTPException(status_code=422, detail="interfaces must not contain duplicates")

    run_id = str(uuid4())
    try:
        state = generation_graph.invoke(
            {
                "source_url": request.swagger_url,
                "selectors": selectors,
                "title": request.title,
                "workflow": [],
            }
        )
    except (DocumentFetchError, DocumentParseError) as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc

    counts = Counter(issue.severity for issue in state["issues"])
    issue_models = [
        ValidationIssueModel(
            severity=issue.severity,
            code=issue.code,
            location=issue.location,
            message=issue.message,
        )
        for issue in state["issues"]
    ]
    return GenerateResponse(
        runId=run_id,
        sourceUrl=state["source_url"],
        selectedCount=len(state["operations"]),
        markdown=state["markdown"],
        quality=QualitySummary(
            errors=counts["ERROR"],
            warnings=counts["WARNING"],
            infos=counts["INFO"],
            issues=issue_models,
        ),
        workflow=state["workflow"],
    )


@app.exception_handler(RuntimeError)
def configuration_error(_, exc: RuntimeError) -> JSONResponse:
    """Avoid exposing stack traces for runtime configuration failures."""
    return JSONResponse(status_code=500, content={"detail": str(exc)})
