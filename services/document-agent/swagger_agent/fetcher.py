"""Bounded Swagger/OpenAPI HTTP loading."""

from __future__ import annotations

import json
from typing import Any
from urllib.parse import urlsplit

import httpx
import yaml


class DocumentFetchError(ValueError):
    """Raised when the input URL cannot provide a usable API document."""


def validate_source_url(value: str) -> str:
    """Allow explicit HTTP URLs without embedded credentials."""
    url = value.strip()
    parsed = urlsplit(url)
    if parsed.scheme not in {"http", "https"} or not parsed.hostname:
        raise DocumentFetchError("swaggerUrl must be a complete http or https URL")
    if parsed.username is not None or parsed.password is not None:
        raise DocumentFetchError("swaggerUrl must not contain embedded credentials")
    return url


def fetch_document(url: str, timeout_seconds: int, max_bytes: int) -> dict[str, Any]:
    """Fetch and parse one JSON or YAML document with a response-size limit."""
    source_url = validate_source_url(url)
    try:
        with httpx.Client(timeout=timeout_seconds, follow_redirects=True) as client:
            with client.stream("GET", source_url, headers={"Accept": "application/json, application/yaml, text/yaml"}) as response:
                response.raise_for_status()
                chunks: list[bytes] = []
                received = 0
                for chunk in response.iter_bytes():
                    received += len(chunk)
                    if received > max_bytes:
                        raise DocumentFetchError(f"Swagger document exceeds {max_bytes} bytes")
                    chunks.append(chunk)
    except DocumentFetchError:
        raise
    except httpx.HTTPError as exc:
        raise DocumentFetchError(f"failed to fetch Swagger document: {exc}") from exc

    raw = b"".join(chunks)
    try:
        text = raw.decode("utf-8-sig")
    except UnicodeDecodeError as exc:
        raise DocumentFetchError("Swagger document must be UTF-8 encoded") from exc
    try:
        parsed = json.loads(text)
    except json.JSONDecodeError:
        try:
            parsed = yaml.safe_load(text)
        except yaml.YAMLError as exc:
            raise DocumentFetchError("response is not valid JSON or YAML") from exc
    if not isinstance(parsed, dict):
        raise DocumentFetchError("Swagger document root must be an object")
    if "swagger" not in parsed and "openapi" not in parsed:
        raise DocumentFetchError("response is not a Swagger 2.0 or OpenAPI 3.x document")
    return parsed
