# SilkBridge 本地安装版交付

## 构建

在仓库根目录运行 `./scripts/build-local.ps1 -Desktop`，或先安装 UI 依赖，再进入 `local/desktop` 执行 `cargo tauri build --bundles nsis,msi`。

默认输出目录为 `local/desktop/src-tauri/target/release/bundle/`，安装包名称由 `productName: SilkBridge` 和当前版本生成。不要把旧目录的安装包视为新仓库已经验证的发布物。当前验证范围见仓库根目录 [docs/validation.md](../../docs/validation.md)。

## 运行与数据

- 桌面宿主：Tauri 2 + Rust；UI：Vue 3 + WebView2。
- 桌面数据库：Windows `%APPDATA%/com.example.swaggerlocalworkbench/workbench.sqlite`。
- 回环 API 默认 `127.0.0.1:7363`。
- 凭据使用系统凭据存储，旧服务名 `swagger-local-workbench` 保留。
- 本地安装程序无需 Java、Maven、MySQL 或 Python；云端与文档服务独立运行。

SQLx migration 负责数据库结构升级。备份与导入使用 `GET /api/v1/backup/export` 和 `POST /api/v1/backup/import`；凭据需要在目标机器重新登记。已有导入 ID 映射限制见 [架构说明](../../docs/architecture.md)。
