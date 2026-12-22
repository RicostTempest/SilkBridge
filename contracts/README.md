# SilkBridge 跨端契约

本目录预留给云端与本地协作协议。目前没有生产级同步接口、共享 Schema 或自动生成的客户端。

双方目前通过 Swagger/OpenAPI 文档交流接口资料；各自已有的 API、流程模型和 SQLite/MySQL 表不能视为已经统一的协议。

本地 JS 工具已有独立的 v1 执行协议：`execute({ input, params, http })` 返回对象，运行器统一包装为 `result`；认证器从 `result.token` 取 Token，TOOL 流程节点通过 `nodes.<id>.result.<field>` 引用数据。规范见 [本地插件工具](../local/docs/plugin-tools.md)。插件与参数方案保留在本地，此协议尚未成为云端发布包、同步或结果上传契约。

本地编排默认支持 `executionMode: "sequence"` 的单路线执行。主卡片使用 `API_REQUEST`：`inputs` 声明 `name`、`mode`（`reference` 或 `fixed`）、`reference/value` 和 `location`（`query`、`path`、`header`、`body`）；`outputs` 声明 `name`、响应 `path` 和 `assign`（如 `vars.userId`），`$` 或空路径表示完整响应对象。运行时会将 `assign` 的 `vars.` 前缀去掉后写入当前路线工作区；因此编辑器可只显示变量名（如 `userId`），也兼容手动填写 `vars.userId`。API 卡片的路径从执行结果根开始：`body` 是接口业务响应体，`$` 是包含 `status`、`headers`、`body` 的完整 HTTP 回包。卡片可选 `beforeCode`/`afterCode`，分别实现 `before(request, vars)` 与 `after(response, vars)`，两个方法共享当前路线工作区并可返回 `{ request|response, vars }` 或直接返回替换对象。运行器将提取结果写入当前项目工作区变量，并保留完整响应供后续卡片使用。不同路线的运行输入和工作区变量相互隔离；旧节点类型仅作为兼容格式，不属于新增卡片契约。

第一阶段建议设计：

1. 对接包：项目、对接事项、接口资料、说明与流程的发布快照。
2. 版本与能力：协议版本、发布版本、内容摘要、最低执行器版本、支持的节点类型。
3. ID 映射：云端资产 ID 与本地 SQLite ID 分离，明确导入和更新规则。
4. 执行摘要：发布版本、运行状态、时间、选定节点结果与人工反馈。
5. 数据边界：凭据与环境值保留本地，结果回传有明确筛选与脱敏规则。

先完成模型审查，再新增带版本的 JSON Schema、示例与兼容验证。不要把当前本地流程 JSON 直接承诺为云端公共 API。

## 固定插件参数

本地插件 v1 参数声明支持可选 `configurable`（默认 true）。false 时须声明同类型 default，方案表单隐藏该字段，保存和运行参数校验拒绝覆盖 default；不影响旧参数声明及旧 SSO 环境字段。

插件可用 `inputs` 声明调用时的外部输入，独立于持久化 `parameters`，支持字段名、标签、类型、必填及默认值。Token 接口增加可选 input 对象，仍兼容旧 account 字段。未声明 inputs 的插件保留原 JSON 输入行为。

本地角色与接口环境解耦：桌面按项目保存角色，每个角色引用自己的插件参数方案或固定 Token，头部栏统一选择角色；Token 适配接口支持 `{profileId, input, tokenHeader}`，不需要环境绑定。旧 sourceId 形式和来源字段继续用于兼容；旧环境角色复制到新的项目角色存储，旧键保留。角色本地存储暂不在 v1 备份或云端同步范围内。
