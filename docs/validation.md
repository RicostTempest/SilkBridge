# 初始化验证记录

日期：2026-10-05。验证目录：`D:\Project\SilkBridge`。本记录针对迁移后的当前源码，不沿用旧项目的测试结论。

## 已通过

| 检查 | 命令/方式 | 结果 |
| --- | --- | --- |
| 云端完整打包 | `./scripts/build-cloud.ps1 -JavaHome D:\Program\Java\jdk17` | Maven clean/package 成功，12 项 Java 测试通过；产物 `cloud/backend/target/silkbridge-cloud.jar` |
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
- GitHub 仓库创建、remote 配置与首次推送留待重启 Codex 后执行。
