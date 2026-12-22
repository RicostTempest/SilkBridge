# 初始化验证记录

日期：2026-10-05。本记录针对迁移后的当前源码，不沿用旧项目的测试结论。

## 已通过

| 检查 | 命令/方式 | 结果 |
| --- | --- | --- |
| 云端完整打包 | `./scripts/build-cloud.ps1` | Maven clean/package 成功，12 项 Java 测试通过；产物 `cloud/backend/target/silkbridge-cloud.jar` |
| 云端前端 | `npm ci --offline --no-audit --no-fund`、`npm run build:java` | TypeScript 检查与 Vite 构建通过；Maven 也完成内置 Node/npm 构建 |
| 本地执行器 | 在 `local/` 执行 `cargo test --locked --offline` | 2 项库测试、8 项执行器测试、11 项路由测试通过，共 21 项 |
| 桌面前端 | 安装依赖后 `npm run build` | TypeScript 与 Vite 构建通过 |
| Tauri 桌面构建 | 在 `local/desktop/` 执行 `cargo tauri build --debug --no-bundle -- --locked --offline` | 构建钩子正确定位 UI，Rust/桌面编译通过，输出 debug EXE |
| 文档服务 | `python -m unittest discover -s tests -v` | 5 项测试通过，覆盖发现、筛选生成、输入拒绝与健康检查 |
| MCP 原生程序 | `cargo build --locked --offline --bin swagger_local_workbench_mcp` | 编译成功 |
| MCP 包装器 | 临时 SQLite，Node 包装器执行 initialize / notifications/initialized / tools/list | 正常返回两条 JSON-RPC 响应，列出 6 个工具，通知没有响应 |
| JAR 内容 | 检查 ZIP 内静态首页与 application.yml | 包含 SilkBridge Cloud 标题；数据库 URL/账号/密码均取环境变量 |
| PowerShell 入口 | PowerShell AST 解析 | 两个构建脚本解析通过 |
| 配置检查 | 在迁移后的有效文本中搜索旧配置实际值，报告仅输出路径 | 未发现原 MySQL 连接配置值 |

## 本次修复与保留

桌面初次检查发现 Rust Tauri 2.11.6 与 npm API 2.12.0 不匹配。已将 API 依赖改为 `~2.11.1`，锁定 2.11.1，重新构建通过。MCP 包装器改为查找 Cargo 实际生成的 `swagger_local_workbench_mcp` 二进制。

数据库迁移 SQL 保留来源文件的字节，`.gitattributes` 禁止迁移文件换行转换，避免改变 SQLx checksum。已有文件结尾空行作为来源内容保留；提交内容检查使用 `git -c core.whitespace=-blank-at-eof diff --cached --check`，其他空白问题仍检查。

## 验证范围与后续事项

- 当前未运行 NSIS/MSI 发行打包、安装或卸载验证；桌面通过 debug 编译。
- 未启动云端服务连接真实 MySQL，未迁移或修改用户已有 SQLite/凭据。
- 云端 npm 安装报告 6 项 high 级依赖审计问题；本次保留原依赖版本，后续单独评估升级及回归。
- 前端仍有部分 bundle 超过 Vite 默认大小提示；Python 测试提示现有 Starlette/httpx 组合弃用警告，测试通过。
- 未执行云端发布、本地同步或结果回传验证，因为这些业务能力尚未实现。

## JS 插件工具验证（2026-10-05）

本次验证针对本地端认证器插件、参数方案与 TOOL 流程节点。云端及文档服务未修改。

| 检查 | 结果 |
| --- | --- |
| `cargo test --locked --offline`（`local/`） | 共 28 项通过，包含 7 项插件集成测试；覆盖多方案、热更新、停用、参数校验、系统凭据保存、SSO 兼容、环境列表读取、流程 result 取值和备份绑定身份 |
| `npm run build`（`local/desktop/ui/`） | TypeScript 检查与 Vite 构建通过；仍有现有 bundle 大小提示 |
| `cargo build --manifest-path local/desktop/src-tauri/Cargo.toml --locked --offline` | Windows 桌面 debug 编译通过 |
| `skill/silkbridge-plugin-debug/scripts/smoke_plugin.py --repo .` | 隔离 SQLite 与本机模拟 SSO 测试通过，覆盖两套参数、热替换、环境认证适配和 TOOL 下游取值 |
| 同脚本指定 `local/plugins/data-process.js` 与样例 input | 通用数据处理插件导入、执行与流程取值通过 |
| skill 验证器 | 仓库 skill 与个人目录安装副本均通过 |
| Windows 桌面界面 | 测试项目的接口与环境正常读取；认证器管理展示首个 SSO 插件，按声明生成参数表单；本地端已重启运行 |
| `git diff --check` | 通过 |

SSO 测试使用本机模拟响应，未以真实账号调用用户 SSO 服务。插件与参数方案暂不包含在旧 v1 项目备份中；含 TOOL 的备份恢复按稳定方案身份检查，缺失绑定时在写入项目前拒绝导入。

### 固定协议与调用输入补充验证

SSO 样例 1.2.0：仅三个可编辑方案参数，六个协议字段隐藏并拒绝 API 覆盖；account 是必填外部调用输入。`cargo test --locked --offline` 共 30 项通过，新增覆盖固定值覆盖拒绝、原方案热更新兼容、调用输入的必填/类型/默认值/未知字段、独立作用域、Token input 接口及流程变量解析。前端构建和模拟 SSO 双方案 smoke 通过，skill 副本同步更新。

### 环境与项目角色解耦验证

`cargo test --locked --offline` 共 31 项通过，新增覆盖无环境时通过 profileId 获取 Token、两套方案独立执行、调用输入校验及不存在的项目拒绝；旧 sourceId 形式仍通过兼容测试。`node --test tests/authRoles.test.mjs` 的 6 项测试覆盖合并各环境旧角色、保留旧键和 Token、ID 冲突、删除不复活、角色与环境独立、旧 SSO 自定义协议迁移。前端生产构建、Tauri debug 编译、隔离模拟 SSO 双方案与 TOOL → ASSERT smoke 均通过。

Windows 桌面核验：环境管理只显示 Swagger/类型/缓存/权重，已有来源绑定已解除；授权认证能添加角色，独立选择已有方案并按插件声明生成 account 输入。真实 SSO 未调用，原参数方案名称和值保留，新增界面测试角色未保存。本地开发模式已重新启动。
