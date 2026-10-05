"""Environment-driven runtime settings."""

from __future__ import annotations

import os
from dataclasses import dataclass


def _positive_int(name: str, default: int) -> int:
    raw_value = os.getenv(name, str(default))
    try:
        value = int(raw_value)
    except ValueError as exc:
        raise RuntimeError(f"{name} must be an integer") from exc
    if value <= 0:
        raise RuntimeError(f"{name} must be greater than zero")
    return value


@dataclass(frozen=True)
class Settings:
    """Runtime limits that can vary between platform environments."""

    fetch_timeout_seconds: int
    max_document_bytes: int
    max_selected_operations: int

    @classmethod
    def from_env(cls) -> "Settings":
        """Build settings without performing external work."""
        return cls(
            fetch_timeout_seconds=_positive_int("SWAGGER_AGENT_FETCH_TIMEOUT_SECONDS", 15),
            max_document_bytes=_positive_int("SWAGGER_AGENT_MAX_DOCUMENT_BYTES", 10 * 1024 * 1024),
            max_selected_operations=_positive_int("SWAGGER_AGENT_MAX_SELECTED_OPERATIONS", 10),
        )
