# Java 服务器版定位

现有 `swagger-translation` 保留为服务器部署实现，不参与 Rust 本地安装包的运行时迁移。

## 服务器版职责

- 在共享环境中管理和聚合多个 Swagger 来源；
- 为团队或其他系统提供稳定的 Swagger/OpenAPI JSON 接口；
- 继续使用 Spring Boot、MySQL 和现有认证/缓存能力；
- 作为本地工作台可登记的远程 API 元数据来源。

## 本地 Rust 版职责

新项目 `swagger-local-workbench` 面向个人本地使用：

- 使用 SQLite 保存本地项目、来源、流程和运行记录；
- 在本机执行 API 调用、数据转换、断言和可复测流程；
- 后续通过 Tauri 打包为不依赖 JDK、Maven、MySQL、Python 的安装程序；
- 外部 Codex 通过本地 MCP/REST 规划流程，执行仍由 Rust 服务负责。

## 两端协作边界

两端只通过公开契约协作，不共享数据库：

1. Java 服务器版提供 Swagger/OpenAPI 地址或 JSON；
2. Rust 本地版登记该地址并缓存到本地 SQLite；
3. 本地流程引用登记的操作执行，必要时请求服务器版或其他业务环境；
4. 本地运行结果、流程快照和凭据引用只保存在本机。

这样可以让服务器版稳定演进，同时让本地版按批次独立替换 Java 运行时。

