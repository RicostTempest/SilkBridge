# SilkBridge 架构与改造边界

## 运行边界

| 组件 | 运行方式 | 存储 | 当前职责 |
| --- | --- | --- | --- |
| Cloud | Spring Boot，默认 7362；Vue 静态资源可随 JAR 部署 | MySQL | 接口项目与来源、缓存、转换、合并、来源认证、服务器代理 |
| Local Desktop | Tauri + Rust，同进程路由；另启回环 HTTP | SQLite、系统凭据存储 | 本地资料、联调流程、执行、结果观测 |
| Local CLI / MCP | Axum HTTP / Rust stdio JSON-RPC | SQLite、系统凭据存储 | 无桌面窗口的本地服务与工具调用 |
| Document Agent | FastAPI + LangGraph，默认 39221 | 当前不依赖共享数据库 | 指定接口文档生成与质量检查 |

同仓库统一产品管理，各组件不共享运行时或数据库。文档服务是可选组件。

桌面 UI 经 Tauri `invoke_api` 调用 Rust 路由。独立 MCP 直接复用 Rust 业务与 SQLite，不依赖桌面进程。本地执行引擎校验 DAG 并按拓扑顺序执行，支持请求、变量、转换、断言、条件分支与有限集合处理。

本地 JS 工具通过嵌入式 QuickJS 独立上下文执行，自包含插件声明参数并实现 `execute({input, params, http})`，统一返回 `{result: {...}}`。插件代码与命名参数方案存 SQLite，secret 参数沿用系统凭据服务存储。认证器使用结果中的 token，TOOL 节点供流程任意取值；同一插件可配置多套方案。支持代码热更新、启停、运行资源限制和方案引用保护，无 Node/Java/Python 运行依赖。原 SSO 字段保留并经同一 JS 样例执行；云端仍使用原实现。参见 [本地插件协议](../local/docs/plugin-tools.md)。

本地编排默认提供单路线顺序执行模式。编辑器以 `API_REQUEST` 接口任务卡片作为唯一主卡片：卡片内选择缓存接口，逐项配置工作区变量或固定值作为 Query、Path、Header、Body 入参，再从响应路径提取字段写入 `vars.*`；`$` 路径可映射完整 HTTP 响应。卡片还提供可选的 `before(request, vars)` 和 `after(response, vars)` QuickJS 插槽，前后置处理在同一工作区内连续执行。完整响应同时保留给后续卡片引用。启用 `workspaceMemory` 后，提取结果可在下一次运行中继续使用；不同路线的工作区变量按项目隔离。旧节点类型仍由执行器兼容读取，但不再作为新增卡片暴露。

参数声明的 configurable=false 表示插件固定协议值；独立 inputs 声明描述调用时的外部输入，界面按其类型和必填信息生成表单。执行前校验输入，参数方案与环境保存不收录调用输入；旧 account 调用形式仍兼容。

本地授权认证按项目集中管理角色。每个角色独立选择固定 Token 或插件参数方案、输入和 Token Header，头部栏从同一列表选择角色；环境管理不再绑定认证器。刷新接口直接接收 profileId，无需 sourceId，切换环境保持角色与授权信息。旧 SSO 角色先迁移为独立插件方案，再解除来源绑定；原来源字段及旧调用形式继续兼容。

## 本次完成的结构调整

原云端项目当前源码进入 `cloud/`；外部本地工作台进入 `local/`；原 `agent-service/` 进入 `services/document-agent/`。

项目名称、浏览器标题、桌面标题、前端包名称及云端 Maven 产物使用 SilkBridge。Java 包与 Rust crate 保留旧名称，避免在结构迁移中混入大量业务改动。

本次修正两个构建入口问题：桌面 npm 钩子显式指定 UI 目录；Node MCP 启动器匹配 Cargo 实际输出的下划线二进制名称。MySQL 连接参数改为环境变量，移除原配置内的默认数据库凭据。

桌面构建还发现原 lockfile 的 `@tauri-apps/api` 为 2.12，而 Rust Tauri 为 2.11；将前端 API 约束收紧到 `~2.11.1`，同步 lockfile，保持两者主次版本一致。

## 需要单独处理的数据兼容问题

- 桌面应用标识保留 `com.example.swaggerlocalworkbench`，桌面数据库保留 Windows `%APPDATA%/com.example.swaggerlocalworkbench/workbench.sqlite`。
- MCP 默认路径与桌面一致；HTTP CLI 当前默认 `%LOCALAPPDATA%/SwaggerLocalWorkbench/workbench.sqlite`，尚未统一。CLI 与 MCP 支持 `WORKBENCH_DATABASE_URL`，桌面仍使用 Tauri 应用数据目录。
- 系统凭据服务键、浏览器缓存键和备份格式中的旧名称保留。本次不搬迁用户数据库或凭据。角色存储另有明确兼容迁移：旧环境角色列表复制为项目级 `silkbridge:auth-roles:<projectId>`，旧键保留备份，新列表不会被旧数据覆盖。
- 备份导入会重新分配来源 ID；流程配置里的来源引用映射与整个导入的事务边界仍需专项修复。
- 新 TOOL 节点保存方案稳定身份并在运行和备份恢复时校验。v1 项目备份不包含插件或参数方案；跨库缺失对应身份时在导入写入前拒绝，不允许误绑同数字 ID。完整插件配置备份与发布需后续独立设计。
- 运行记录保留流程快照，但不等同于完整固定版本的接口发布包。
- 请求、响应和节点跟踪可能含敏感业务数据。当前没有云端回传功能，后续回传必须设计用户选择与数据筛选。

## 推荐建设顺序

1. 确定对接事项、接口资产、说明与联调流程的产品对象及权限范围。
2. 在 `contracts/` 明确发布包版本、跨端 ID、节点能力与导入更新规则。
3. 云端实现发布与权限；本地实现订阅/导入和版本对应。
4. 最后实现执行摘要回传、人工反馈和对接验收记录。

现有 Swagger 转换保留为接口资产导入能力。先形成一次对接从资料到执行反馈的闭环，再扩展通用编排。
