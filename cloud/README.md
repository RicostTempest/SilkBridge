# SilkBridge Cloud

云端接口资产管理服务，Spring Boot 3 / Java 17 / MySQL，前端为 Vue 3 / TypeScript / Vite。

目前提供项目、Swagger 来源、缓存、转换、合并、来源认证与服务器调试代理。团队权限、对接包发布与执行结果接收属于后续产品建设，尚未实现。

从仓库根目录执行 `./scripts/build-cloud.ps1 -JavaHome <JDK17目录>`，产物为 `cloud/backend/target/silkbridge-cloud.jar`，默认服务端口为 `7362`。启动前设置 `MYSQL_URL`、`MYSQL_USERNAME`、`MYSQL_PASSWORD`，详见 [.env.example](.env.example)。

前端开发：在 `web/` 执行 `npm ci` 和 `npm run dev`，访问端口 `5173`，`/api` 代理到本机 `7362`。Maven 打包自动构建前端并将静态资源写入后端。

保留 `com.example.swaggertranslation` Java 包与旧配置前缀。IDE 导入本目录的 `pom.xml`；`.run/` 配置以本目录作为项目根目录。

`docs/` 中的 API 和旧部署边界资料来自原工程；产品边界以仓库根目录 [架构说明](../docs/architecture.md) 为准。
