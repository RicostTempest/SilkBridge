<p align="center"><img src="local/desktop/src-tauri/icons/icon.png" width="84" alt="SilkBridge"></p>

# SilkBridge

SilkBridge 是一个 API 联调工作台。你可以导入 Swagger 文档，选择环境和调用角色，把多个接口串成可重复执行的流程，再逐步查看请求、响应和断言结果。

[桌面与本地服务](local/README.md) · [云端管理](cloud/README.md) · [MCP 接入](local/docs/mcp.md) · [文档生成](services/document-agent/README.md) · [架构说明](docs/architecture.md)

## 先选一个入口

| 想完成的任务 | 运行组件 | 技术栈 |
| --- | --- | --- |
| 本地调试接口、配置认证、执行流程、查看运行记录 | [Local](local/) | Rust、SQLite、Tauri 2、Vue 3 |
| 集中管理 Swagger 来源、缓存、转换、合并和调试代理 | [Cloud](cloud/) | Spring Boot、MySQL、Vue 3 |
| 为选定接口生成 Markdown 联调文档并检查质量 | [Document Agent](services/document-agent/) | Python 3.11、FastAPI、LangGraph |

三个组件可独立运行。只用桌面端时，无需启动云端或文档服务。**云端发布、本地同步和结果回传仍在设计中**，进度见 [跨端协议](contracts/README.md)。

## 快速开始

以下命令使用 Windows PowerShell。先克隆仓库，之后各节均从仓库根目录开始。

```powershell
git clone https://github.com/RicostTempest/SilkBridge.git
Set-Location SilkBridge
```

### 启动桌面工作台

准备 Rust stable、Node.js 和 npm、Microsoft C++ Build Tools、WebView2。已安装 Tauri 2 CLI 时可跳过第一行。

```powershell
cargo install tauri-cli --version '^2' --locked
Set-Location local/desktop/ui
npm ci
Set-Location ..
cargo tauri dev
```

以“创建订单后查询详情”为例，在测试环境跑通第一条流程。

1. 新建项目，在环境管理中添加测试用 Swagger 来源并刷新接口列表。
2. 如果接口需要认证，在授权认证中添加角色，选择固定 Token 或认证器参数方案。在顶部选择该角色。
3. 在流程中依次添加创建订单、查询订单两个接口任务。将第一个响应中的订单 ID 提取为工作区变量 `orderId`，在第二个任务的对应参数中填写 `${vars.orderId}`。
4. 执行流程，在运行记录中核对第二个请求携带的 ID 和返回结果。工作区变量可跨次复用，重新执行前请检查旧值。

流程按拓扑顺序执行，暂不支持并发。需要两阶段 SSO 或自定义数据处理时，参阅 [JS 插件协议与示例](local/docs/plugin-tools.md)。

### 只启动本地 HTTP 服务

安装 Rust stable 后运行以下命令。服务默认监听 `127.0.0.1:7363`。

```powershell
cargo run --locked --manifest-path local/Cargo.toml --bin swagger-local-workbench
```

在另一个终端执行 `Invoke-RestMethod http://127.0.0.1:7363/health` 检查服务和数据库。CLI 与桌面端默认使用不同的 SQLite 文件，配置方法见 [本地存储说明](local/README.md)。

### 启动云端管理服务

准备 JDK 17、Maven 和独立的 MySQL 数据库。按 [环境变量示例](cloud/.env.example) 在当前进程设置 `MYSQL_URL`、`MYSQL_USERNAME` 和 `MYSQL_PASSWORD`。Spring Boot 不会自动读取示例文件。启动时会执行 [初始化 SQL](cloud/backend/src/main/resources/schema.sql)。

```powershell
./scripts/build-cloud.ps1
java -jar ./cloud/backend/target/silkbridge-cloud.jar
```

构建脚本会将前端打包进 JAR。启动后访问 [本机云端管理页](http://localhost:7362)。单独开发前端时，按 [Cloud 开发说明](cloud/README.md) 启动 Vite。

## 安全与兼容

- 团队权限尚未实现。请在可信网络中运行调试代理，本地服务保留回环监听。
- 仅导入可信 JS 插件。请求、响应、运行记录和备份可能包含敏感数据，分享前请脱敏。
- 旧版 v1 项目备份不包含插件及其参数方案。跨设备恢复前请先核对依赖，详见 [插件说明](local/docs/plugin-tools.md)。
- 为兼容已有数据和工具，Java 包名、Rust crate、桌面应用标识及凭据键仍沿用历史名称。

## 开发与验证

| 检查项 | 在仓库根目录执行 |
| --- | --- |
| Rust 执行器与集成测试 | `cargo test --locked --manifest-path local/Cargo.toml` |
| 桌面角色迁移测试 | `node --test local/desktop/ui/tests/authRoles.test.mjs` |
| 桌面前端构建 | 安装依赖后执行 `npm --prefix local/desktop/ui run build` |
| 本地构建及桌面打包 | `./scripts/build-local.ps1 -Desktop` |
| 云端测试与打包 | `./scripts/build-cloud.ps1` |
| 文档服务 | 按 [服务说明](services/document-agent/README.md) 安装依赖并运行测试 |

更多资料见 [插件调试工具](skill/silkbridge-plugin-debug/SKILL.md)、[架构与数据路径](docs/architecture.md) 和 [历史验证记录](docs/validation.md)。
