# SilkBridge Desktop

桌面版由 Tauri 2、Rust、SQLite 和 Vue 3 + TypeScript 构成。安装后无需 Java、MySQL 或 Python。桌面 UI 通过 Tauri `invoke` 调用 Rust 本地命令；Rust 内部复用同一套应用路由和业务逻辑。外部 Codex 通过独立的 Rust stdio MCP Server 接入，不提供远程 HTTP MCP 入口。旧 Vue 工作台的项目、Swagger 来源、API 文档与调试交互已迁入；“流程编排”增加按执行顺序预览节点、执行历史和节点结果检查。

## 开发

需要 Rust stable、Node.js/npm、Tauri 2 的 Windows 构建依赖（Microsoft C++ Build Tools 与 WebView2）。

```powershell
cd desktop/ui
npm ci
cd ..
cargo install tauri-cli --version '^2'
cargo tauri dev
```

## 打包

```powershell
cd desktop
cargo tauri build
```

Windows 安装包会写入当前用户的应用数据目录，SQLite 数据库文件为 `workbench.sqlite`。卸载程序默认不会代替用户清理该数据目录；备份和迁移可通过本地 API `/api/v1/backup/export` 与 `/api/v1/backup/import` 完成。

流程定义支持在节点图中拖拽布局、连线编排和节点配置；Rust 会校验拓扑依赖、拒绝环路，并按拓扑顺序执行。桌面编辑器只新增 `API_REQUEST` 接口任务卡片：从缓存接口中选择 API，卡片可读取对应 OpenAPI 的请求参数与响应定义，批量勾选后导入入参绑定和出参提取配置，也可继续手动编辑；提取结果写入当前路线的工作区变量。历史 JSON 中的其它节点类型继续兼容读取，流程定义 JSON 仍保留供高级编辑。
