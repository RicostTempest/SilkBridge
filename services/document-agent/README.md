# SilkBridge Document Agent

基于 FastAPI 和 LangGraph 的 Swagger/OpenAPI 局部文档生成服务。初版实现两个阶段：

1. 确定性解析、接口筛选、必填/约束/字典/完整性校验和 Markdown 渲染。
2. 使用 LangGraph 固化“拉取、规范化与筛选、校验、渲染、复核”工作流。

服务只接受完整的 `http://` 或 `https://` Swagger/OpenAPI URL。生成时必须明确传入接口路径和 Method，单次默认最多生成 10 个接口，不会隐式生成整份 Swagger。

## 运行

需要 Python 3.11。在当前模块目录安装依赖并启动：

```bash
python -m pip install -r requirements.txt
python service.py
```

监听地址读取：

- `OMNI_MODULE_HOST`，默认 `127.0.0.1`
- `OMNI_MODULE_PORT`，默认 `39221`

其他运行参数见 `model-module.json`，均可通过环境变量覆盖。健康检查为 `GET /health`。

## 1. 查询可选接口

```http
POST /api/v1/interfaces/discover
Content-Type: application/json
```

```json
{
  "swaggerUrl": "http://127.0.0.1:7362/api/projects/1/sources/2/swagger2-json"
}
```

## 2. 生成指定接口文档

```http
POST /api/v1/documents/generate
Content-Type: application/json
```

```json
{
  "swaggerUrl": "http://127.0.0.1:7362/api/projects/1/sources/2/swagger2-json",
  "title": "智能体模型选择前端联调文档",
  "interfaces": [
    {"method": "POST", "path": "/chatapplication/v2/saveModels"},
    {"method": "GET", "path": "/chatagent/api/getModels"},
    {"method": "POST", "path": "/chatagent/api/answerQuestion"}
  ]
}
```

返回值包含 Markdown、质量汇总、逐项问题和实际执行的 Graph 节点。Swagger 中未声明的信息会标记为待补充，不由智能体猜测。

## 验证

```bash
python -m unittest discover -s tests -v
```

测试通过临时 HTTP 服务提供完整 URL，覆盖接口发现、只生成已选接口、必填字段、字典、质量报告和 LangGraph 节点序列。

## 当前边界

- 支持 Swagger 2.0 JSON/YAML 和 OpenAPI 3.x JSON/YAML。
- 支持本地 `$ref`；外部文件 `$ref` 暂不解析。
- 当前不调用 LLM，保证必填、类型和枚举事实可复现。语义补全和人工确认属于后续阶段。
- 本模块仅完成开发期平台约束，尚未执行离线依赖打包或平台部署验证。
