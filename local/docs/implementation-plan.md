# Rust 本地工作台分批实施方案

## 双项目职责

| 项目 | 定位 | 数据库 | 发布方式 |
| --- | --- | --- | --- |
| `swagger-translation` | 服务器部署版 | MySQL | Java/Spring Boot 服务 |
| `swagger-local-workbench` | 个人本地版 | SQLite | Rust + Tauri 安装包 |

服务器版继续承担共享环境的 Swagger 聚合、统一访问和已有 Java API 兼容；本地版不反向依赖 Java 服务，必要时可以把服务器版暴露的 Swagger 地址登记为本地来源。

## 批次定义

1. **基础骨架**：已完成。SQLite、项目/来源、健康检查、Swagger 检查。
2. **Swagger 能力**：已完成首版。Swagger2 转 OpenAPI3、来源缓存、多来源软合并、操作检索。
3. **流程执行**：已完成首版。JSON 流程定义、变量、JSON 提取、断言、条件、有限集合处理和运行记录。
4. **可观测工作台**：已完成可用首版。Tauri 工作台可编辑流程并展示运行与节点结果；SSE/实时推送作为后续优化，不阻塞本地复测。
5. **外部 Codex**：已完成首版。通过独立 Rust stdio MCP Server 提供工具，Codex 只规划流程，Rust 负责校验和执行；桌面版不提供远程 HTTP MCP 入口。
6. **桌面交付**：已完成首版。Tauri 2、Windows Credential Manager、NSIS/MSI 安装包、JSON 备份导入导出。

## 设计原则

- 先建立稳定的 Rust 领域模型，再接入 Tauri UI；
- 流程执行采用主链 + 条件/有限循环，代码运行卡片仅提供受限 JavaScript `main(...)`，暂不实现并发和任意外部脚本运行；
- 外部调用只能引用已登记来源及其 Swagger 操作；
- 每次运行保存流程快照，保障历史可复现；
- Token 只保存凭据引用，敏感字段默认脱敏；
- 每一批都保持可运行、可测试，不能把 Java 切换和流程编排绑定到同一次发布。

## 当前交付门槛

- `cargo test`：11 个测试全部通过；
- `cargo check --manifest-path desktop/src-tauri/Cargo.toml`：通过；
- `cargo tauri build --bundles nsis,msi`：通过；
- release exe 启动后 `/health`：通过；
- 安装包内不包含 JDK、Maven、MySQL 或 Python 运行时。
