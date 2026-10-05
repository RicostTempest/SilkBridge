"""End-to-end API tests using a real complete HTTP Swagger URL."""

from __future__ import annotations

import functools
import threading
import unittest
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from fastapi.testclient import TestClient

from swagger_agent.api import app


FIXTURES = Path(__file__).resolve().parent / "fixtures"


class QuietHandler(SimpleHTTPRequestHandler):
    """Serve fixtures without writing request lines to test output."""

    def log_message(self, format: str, *args: object) -> None:
        return


class AgentApiTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        handler = functools.partial(QuietHandler, directory=str(FIXTURES))
        cls.server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.swagger_url = f"http://127.0.0.1:{cls.server.server_port}/agent-model-swagger.json"
        cls.client = TestClient(app)

    @classmethod
    def tearDownClass(cls) -> None:
        cls.server.shutdown()
        cls.server.server_close()
        cls.thread.join(timeout=2)

    def test_health_is_side_effect_free(self) -> None:
        response = self.client.get("/health")
        self.assertEqual(200, response.status_code)
        self.assertEqual({"ok": True}, response.json())

    def test_discover_lists_all_interfaces(self) -> None:
        response = self.client.post("/api/v1/interfaces/discover", json={"swaggerUrl": self.swagger_url})
        self.assertEqual(200, response.status_code, response.text)
        payload = response.json()
        self.assertEqual("2.0", payload["specification"])
        self.assertEqual(4, payload["total"])
        self.assertEqual("POST", payload["interfaces"][0]["method"])

    def test_generate_only_selected_interfaces(self) -> None:
        response = self.client.post(
            "/api/v1/documents/generate",
            json={
                "swaggerUrl": self.swagger_url,
                "title": "智能体模型选择前端联调文档",
                "interfaces": [
                    {"method": "POST", "path": "/chatapplication/v2/saveModels"},
                    {"method": "GET", "path": "/chatagent/api/getModels"},
                    {"method": "POST", "path": "/chatagent/api/answerQuestion"}
                ]
            },
        )
        self.assertEqual(200, response.status_code, response.text)
        payload = response.json()
        markdown = payload["markdown"]
        self.assertEqual(3, payload["selectedCount"])
        self.assertIn("POST /chatapplication/v2/saveModels", markdown)
        self.assertIn("GET /chatagent/api/getModels", markdown)
        self.assertIn("POST /chatagent/api/answerQuestion", markdown)
        self.assertNotIn("/chatagent/api/answerQuestionNoStream", markdown)
        self.assertIn("`body.agentId`", markdown)
        self.assertIn("`Array<object>`", markdown)
        self.assertIn("`body.modelList[].defaultFlag`", markdown)
        self.assertIn("`1`：是", markdown)
        self.assertIn("`true`", markdown)
        self.assertIn("文档完整性报告", markdown)
        self.assertEqual(
            ["load_swagger", "normalize_and_select", "validate", "render_markdown", "review_document"],
            payload["workflow"],
        )

    def test_generate_rejects_unknown_interface(self) -> None:
        response = self.client.post(
            "/api/v1/documents/generate",
            json={
                "swaggerUrl": self.swagger_url,
                "interfaces": [{"method": "GET", "path": "/missing"}],
            },
        )
        self.assertEqual(422, response.status_code)
        self.assertIn("interfaces not found", response.json()["detail"])

    def test_generate_requires_at_least_one_interface(self) -> None:
        response = self.client.post(
            "/api/v1/documents/generate",
            json={"swaggerUrl": self.swagger_url, "interfaces": []},
        )
        self.assertEqual(422, response.status_code)


if __name__ == "__main__":
    unittest.main()
