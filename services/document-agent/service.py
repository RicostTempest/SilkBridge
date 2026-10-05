"""Business entry for the Swagger Markdown agent service."""

from __future__ import annotations

import os

import uvicorn

from swagger_agent.api import app


def main() -> None:
    """Start the HTTP service using the Omni listener contract."""
    host = os.getenv("OMNI_MODULE_HOST", "127.0.0.1")
    port = int(os.getenv("OMNI_MODULE_PORT", "39221"))
    uvicorn.run(app, host=host, port=port)


if __name__ == "__main__":
    main()
