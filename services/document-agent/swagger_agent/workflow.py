"""LangGraph workflow that fixes the generation stages."""

from __future__ import annotations

from typing import Any, TypedDict

from langgraph.graph import END, START, StateGraph

from .config import Settings
from .fetcher import fetch_document, validate_source_url
from .models import DocumentInfo, OperationDoc, ValidationIssue
from .parser import parse_selected_operations, read_info
from .renderer import render_markdown
from .validator import review_rendered_document, validate_document


class WorkflowState(TypedDict, total=False):
    source_url: str
    selectors: list[tuple[str, str]]
    title: str | None
    document: dict[str, Any]
    info: DocumentInfo
    operations: list[OperationDoc]
    issues: list[ValidationIssue]
    markdown: str
    workflow: list[str]


def create_generation_graph(settings: Settings):
    """Compile the stage-one and stage-two workflow once per service process."""
    def load_document(state: WorkflowState) -> dict[str, Any]:
        source_url = validate_source_url(state["source_url"])
        document = fetch_document(source_url, settings.fetch_timeout_seconds, settings.max_document_bytes)
        return {"source_url": source_url, "document": document, "workflow": ["load_swagger"]}

    def normalize_and_select(state: WorkflowState) -> dict[str, Any]:
        info = read_info(state["document"])
        operations = parse_selected_operations(state["document"], state["selectors"])
        return {"info": info, "operations": operations, "workflow": [*state["workflow"], "normalize_and_select"]}

    def validate(state: WorkflowState) -> dict[str, Any]:
        issues = validate_document(state["info"], state["operations"])
        return {"issues": issues, "workflow": [*state["workflow"], "validate"]}

    def render(state: WorkflowState) -> dict[str, Any]:
        markdown = render_markdown(
            state.get("title"), state["info"], state["source_url"], state["operations"], state["issues"]
        )
        return {"markdown": markdown, "workflow": [*state["workflow"], "render_markdown"]}

    def review(state: WorkflowState) -> dict[str, Any]:
        review_issues = review_rendered_document(state["markdown"], state["operations"])
        if not review_issues:
            return {"workflow": [*state["workflow"], "review_document"]}
        issues = [*state["issues"], *review_issues]
        markdown = render_markdown(
            state.get("title"), state["info"], state["source_url"], state["operations"], issues
        )
        return {"issues": issues, "markdown": markdown, "workflow": [*state["workflow"], "review_document"]}

    graph = StateGraph(WorkflowState)
    graph.add_node("load_document", load_document)
    graph.add_node("normalize_and_select", normalize_and_select)
    graph.add_node("validate", validate)
    graph.add_node("render", render)
    graph.add_node("review", review)
    graph.add_edge(START, "load_document")
    graph.add_edge("load_document", "normalize_and_select")
    graph.add_edge("normalize_and_select", "validate")
    graph.add_edge("validate", "render")
    graph.add_edge("render", "review")
    graph.add_edge("review", END)
    return graph.compile()
