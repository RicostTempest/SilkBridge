"""Print a reproducible three-interface Markdown example through the public API."""

from __future__ import annotations

import functools
import sys
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from fastapi.testclient import TestClient


MODULE_ROOT = Path(__file__).resolve().parents[1]
FIXTURE_ROOT = MODULE_ROOT / "tests" / "fixtures"
sys.path.insert(0, str(MODULE_ROOT))

from swagger_agent.api import app  # noqa: E402


class QuietHandler(SimpleHTTPRequestHandler):
    """Serve the example document without access-log noise."""

    def log_message(self, format: str, *args: object) -> None:
        return


def main() -> None:
    """Generate a sample using a complete temporary HTTP URL."""
    handler = functools.partial(QuietHandler, directory=str(FIXTURE_ROOT))
    server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        swagger_url = f"http://127.0.0.1:{server.server_port}/agent-model-swagger.json"
        response = TestClient(app).post(
            "/api/v1/documents/generate",
            json={
                "swaggerUrl": swagger_url,
                "title": "智能体模型选择前端联调文档",
                "interfaces": [
                    {"method": "POST", "path": "/chatapplication/v2/saveModels"},
                    {"method": "GET", "path": "/chatagent/api/getModels"},
                    {"method": "POST", "path": "/chatagent/api/answerQuestion"},
                ],
            },
        )
        response.raise_for_status()
        print(response.json()["markdown"], end="")
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=2)


if __name__ == "__main__":
    main()
