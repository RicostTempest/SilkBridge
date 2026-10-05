# SilkBridge Local

Rust + SQLite 本地 API 工作台和执行器，桌面应用为 Tauri 2 + Vue 3。与同仓库 `cloud/` 各自运行、各自存储数据。

已有接口资料管理、Swagger 缓存与转换、调试代理、流程图、六类节点、执行记录、凭据存储、JSON 备份和独立 stdio MCP。云端同步与结果回传尚未实现。

## HTTP 服务与测试

在本目录执行：

```powershell
cargo test --locked
cargo run --bin swagger-local-workbench
Invoke-RestMethod http://127.0.0.1:7363/health
```

`WORKBENCH_BIND` 默认 `127.0.0.1:7363`，`WORKBENCH_DATABASE_URL` 可指定 SQLite URL。CLI 默认数据库为 `%LOCALAPPDATA%/SwaggerLocalWorkbench/workbench.sqlite`。桌面与 MCP 的默认路径为 `%APPDATA%/com.example.swaggerlocalworkbench/workbench.sqlite`；当前尚未统一，需要共享数据时显式指定 CLI/MCP 的数据库 URL。详细边界见 [架构说明](../docs/architecture.md)。

## 桌面开发与打包

安装 Rust stable、Node.js/npm、Tauri 2 CLI、Microsoft C++ Build Tools、WebView2。Tauri CLI 可通过 `cargo install tauri-cli --version '^2' --locked` 安装。

```powershell
Set-Location desktop/ui
npm ci
Set-Location ..
cargo tauri dev
# 或在同一目录生成安装包
cargo tauri build
```

桌面构建钩子显式使用 `desktop/ui`；前端开发端口 `5500`。运行 Tauri 命令时使用 `desktop/` 目录。安装后无需 Node.js、Java、MySQL 或 Python。

## MCP 与兼容

```powershell
cargo build --release --locked --bin swagger_local_workbench_mcp
node packages/mcp-server/bin/swagger-local-workbench-mcp.js
```

原生二进制文件名为 `swagger_local_workbench_mcp.exe`（Windows），下划线是 Cargo 默认命名。Node 启动器也提供 `silkbridge-mcp` 命令别名。详情见 [docs/mcp.md](docs/mcp.md)。

旧 Rust crate、应用标识、凭据键和备份格式保持兼容；已有数据库不会在创建本仓库时自动迁移。流程执行按 DAG 拓扑顺序进行，`FOR_EACH` 是有限集合处理，尚未提供通用嵌套循环或任意脚本。
