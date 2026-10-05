# 项目边界

## 项目定位

本项目用于管理多个 Swagger2 JSON 地址，将每个来源分别转换为 Swagger3 / OpenAPI3 JSON，并提供面向开发者与 MCP 服务的浏览、调试和 JSON 访问能力。

项目不是接口设计平台，也不是接口文档维护平台。接口定义来源于已配置的 Swagger2 地址，系统只负责拉取、转换、展示和访问。

## 核心目标

- 管理一个项目下的多个 Swagger2 来源地址。
- 将 Swagger2 统一转换为 Swagger3 / OpenAPI3。
- 按来源浏览和调试各自的接口定义。
- 在文档模式中查看接口参数结构与 JSON 示例。
- 在调试模式中根据环境访问真实接口。
- 暴露 Swagger JSON 访问路由，方便 MCP 服务、外部工具或脚本直接读取。

## 页面边界

### 左侧项目与接口导航

左侧导航用于快速定位项目与接口，不承担接口设计职责。

需要包含：

- 项目或模块切换入口。
- 接口分组树。
- 接口搜索。
- HTTP Method 标识，例如 `GET`、`POST`、`PUT`、`DELETE`。
- 当前接口选中态。
- 分组展开与收起。

接口树的数据来源为当前所选 Swagger 来源对应的 Swagger3 / OpenAPI3 结果。

### 顶部接口标签

顶部标签用于在多个已打开接口之间切换。

标签需要展示：

- HTTP Method。
- 接口名称。
- 当前激活态。

### 右上角设置区

右上角设置区承载项目级辅助能力，包括环境选择与 Swagger JSON 访问入口。

需要包含：

- 环境选择。
- 项目配置入口。
- Swagger JSON 访问入口。
Swagger JSON 访问入口用于让用户查看和复制外部可访问路由，尤其服务于 MCP 对接。

## 文档模式

文档模式只负责展示转换后的接口结构，不提供接口维护能力。

请求参数展示要求：

- 支持 `Header` 参数展示。
- 支持 `Body` 参数展示。
- 当前阶段只考虑 `application/json`。
- JSON Body 支持对象层级展开与折叠。
- 左侧展示参数说明。
- 右侧展示 JSON 示例。

左侧参数说明包含：

- 参数名。
- 类型。
- 是否必填。
- 描述。
- 示例值。
- 子对象结构。

右侧示例展示完整 JSON 请求体。

## 调试模式

调试模式用于基于当前环境直接访问真实接口。

需要包含：

- 完整请求路由。
- HTTP Method。
- JSON Body 编辑区。
- Header 参数编辑区。
- 发送按钮。
- 返回响应区。

完整请求路由由当前环境地址与接口路径拼接而成。

示例：

```text
POST https://test.example.com/assessment/task/org/add
```

切换环境后，完整请求路由必须同步变化。

当前阶段只考虑 JSON 请求：

- 请求体格式为 `application/json`。
- 支持 JSON 编辑。
- 支持 JSON 格式化。
- 可提示 JSON 语法错误。

响应区需要展示：

- HTTP 状态码。
- 响应 JSON。
- 请求失败信息。
- 加载状态。
- 未发送请求时的空状态。

## Swagger JSON 访问能力

为了方便 MCP 服务、外部工具和脚本对接，需要提供稳定的 JSON 访问路由。

### Swagger2 JSON API

功能名称：`swagger2jsonapi`

用途：

- 查看项目中某个 Swagger2 来源的原始 JSON。
- 方便 MCP 服务了解原始接口定义。
- 辅助排查 Swagger2 到 Swagger3 转换前的数据问题。

建议路由：

```http
GET /api/projects/{projectId}/sources/{sourceId}/swagger2-json
```

返回内容：

- 指定来源拉取到的原始 Swagger2 JSON。
- 不做 Swagger3 转换。
- 不做多来源聚合。

### Swagger3 JSON API

功能名称：`swagger3json`

用途：

- 查看某个 Swagger 来源转换后的 Swagger3 / OpenAPI3 JSON。
- 作为 MCP 服务的主要读取入口。
- 作为外部工具导入 OpenAPI3 的标准地址。

建议路由：

```http
GET /api/projects/{projectId}/sources/{sourceId}/swagger3-json
```

行为：

- 返回指定来源转换后的 Swagger3 JSON。
- 返回结构应为标准 OpenAPI3 JSON。

### 右上角设置中的展示方式

在右上角设置区增加“Swagger JSON”入口。

打开后展示：

- 项目名称。
- 已启用 Swagger 来源数量。
- 当前后端服务地址。
- Swagger2 JSON API 路由列表。
- Swagger3 JSON API 路由列表。
- 每个路由的复制按钮。
- 最近一次拉取时间。
- 明确提示这些 JSON 由当前后端服务实时拉取并返回，不单独落库，也不走 Redis 缓存。

路由展示示例：

```text
210 Swagger2 原始 JSON
GET http://127.0.0.1:8080/api/projects/1/sources/2/swagger2-json

210 Swagger3 转换 JSON
GET http://127.0.0.1:8080/api/projects/1/swagger3-json?sourceId=2
```

该入口只负责查看和复制路由，不承担 Swagger 来源编辑职责。

## 明确不做

当前阶段不包含：

- 接口文档编辑。
- 接口设计。
- 从页面反向生成接口定义。
- Mock 管理。
- 测试用例管理。
- 代码生成作为核心能力。
- 多种 Body 类型完整支持。
- 复杂权限协作流程。
- 复杂环境变量表达式系统。

## 对外边界总结

项目对外提供三类能力：

- Web 工作台：按来源浏览接口、查看 JSON 参数结构、执行 JSON 调试请求。
- Swagger3 JSON：提供单来源转换后的 OpenAPI3 JSON，作为 MCP 和外部工具的主要入口。
- Swagger2 JSON：提供原始 Swagger2 JSON，作为转换前排查和 MCP 辅助读取入口。
