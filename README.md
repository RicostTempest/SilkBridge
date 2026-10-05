# SilkBridge

**对接协作工作台：云端管理接口资产，本地执行联调流程。**

Silk 是连接系统的丝线，Bridge 是协作与执行之间的桥梁。项目从 Swagger 转换工具发展而来，新的结构覆盖云端管理、本地执行和对接文档生成。现有蜘蛛风格图标作为初始视觉资产保留。

## 项目结构

```text
SilkBridge/
├── cloud/                       # Spring Boot + MySQL + Vue 云端服务
│   ├── backend/
│   ├── web/
│   ├── docs/
│   └── pom.xml
├── local/                       # Rust + SQLite 本地执行器
│   ├── src/                     # HTTP 服务、执行引擎、stdio MCP
│   ├── migrations/
│   ├── tests/
│   ├── desktop/                 # Tauri 2 桌面壳 + Vue UI
│   └── packages/mcp-server/     # Node 原生 MCP 启动器
├── services/document-agent/     # 可选：FastAPI + LangGraph 文档服务
├── contracts/                   # 云端与本地的协议设计入口
├── docs/                        # 架构、迁移基线、验证与接续说明
└── scripts/                     # Windows 构建入口
```

采用单仓库管理产品，三个组件各自构建、部署和升级。本地安装程序不依赖 Java、MySQL 或 Python。

## 当前能力与下一步

| 部分 | 已有实现 | 后续建设 |
| --- | --- | --- |
| Cloud | 项目与 Swagger 来源管理、缓存、转换、软合并、来源认证、服务器调试代理 | 团队身份与权限、对接事项、资产版本与发布 |
| Local | 接口资料与调试、流程图、条件/变量/转换/断言/集合节点、顺序执行、运行记录、备份、凭据存储、独立 MCP | 接收发布包、版本对应、选择性回传结果 |
| Document Agent | 指定接口的 Markdown 生成、质量检查、确定性 LangGraph 工作流 | 补充产品协作与人工确认能力 |

**云端发布、本地同步、执行结果回传尚未实现。** `contracts/` 目前只有设计说明。执行引擎按有向无环图的拓扑顺序运行，尚未提供通用任意脚本或并发编排。

## 本地开发

云端需要 JDK 17、Maven、Node.js/npm 和 MySQL。数据库连接从进程环境读取：`MYSQL_URL`、`MYSQL_USERNAME`、`MYSQL_PASSWORD`；示例见 [cloud/.env.example](cloud/.env.example)。Spring Boot 不会自动加载该文件，请在终端、IDE 或部署环境设置变量。

```powershell
./scripts/build-cloud.ps1 -JavaHome 'D:\Program\Java\jdk17'
java -jar ./cloud/backend/target/silkbridge-cloud.jar
```

云端默认端口 `7362`，前端开发端口 `5173`。单独开发前端：进入 `cloud/web`，执行 `npm ci`、`npm run dev`。IDE 可导入 `cloud/pom.xml`。

本地执行器需要 Rust stable，桌面构建还需要 Node.js/npm、Tauri 2 CLI、Microsoft C++ Build Tools 和 WebView2。

```powershell
./scripts/build-local.ps1
cargo run --manifest-path ./local/Cargo.toml --bin swagger-local-workbench

# 桌面开发：先 npm ci 安装 local/desktop/ui 的依赖
Set-Location ./local/desktop
cargo tauri dev
```

本地 HTTP 默认监听 `127.0.0.1:7363`；桌面 UI 开发端口 `5500`。详细操作见 [local/README.md](local/README.md)，独立 MCP 使用见 [local/docs/mcp.md](local/docs/mcp.md)。

文档服务独立安装 Python 3.11 依赖，默认监听 `127.0.0.1:39221`，见 [services/document-agent/README.md](services/document-agent/README.md)。

## 迁移与兼容

此仓库从两个原项目的当前有效工作区创建，包含未提交的应用源码；原目录保留，旧 Git 历史未导入。构建产物、依赖目录、数据库、真实环境配置及临时参考工程不进入新仓库。

对外项目名称统一为 SilkBridge；Java 包、Rust crate、桌面应用标识、凭据服务名和已有备份格式中的旧名称暂时保留，以便沿用已有数据和工具。数据库路径差异与后续改造边界见 [docs/architecture.md](docs/architecture.md)。

迁移来源见 [docs/migration-baseline.json](docs/migration-baseline.json)，测试记录见 [docs/validation.md](docs/validation.md)。本次只建立本地 Git，GitHub 创建和初次推送见 [docs/handoff.md](docs/handoff.md)。
