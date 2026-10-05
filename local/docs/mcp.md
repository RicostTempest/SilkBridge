# SilkBridge MCP 接入

MCP Server 是独立 Rust 进程，使用 stdio JSON-RPC，直接复用 SQLite、接口与流程执行能力，不依赖桌面窗口。桌面 Vue 通过 Tauri 命令访问业务。

在 `local/` 构建：

```powershell
cargo build --release --locked --bin swagger_local_workbench_mcp
```

MCP 客户端配置示例：

```json
{
  "mcpServers": {
    "silkbridge": {
      "command": "D:/Project/SilkBridge/local/target/release/swagger_local_workbench_mcp.exe"
    }
  }
}
```

也可以运行 Node 包装器 `node D:/Project/SilkBridge/local/packages/mcp-server/bin/swagger-local-workbench-mcp.js`；包装器查找 `local/target/release`、`local/target/debug` 下的原生程序，或读取 `SWAGGER_LOCAL_WORKBENCH_MCP_BIN` 指定路径。npm 包提供 `silkbridge-mcp` 与旧名称两个命令别名。

MCP 默认读取桌面使用的 SQLite。Windows 默认路径为 `%APPDATA%/com.example.swaggerlocalworkbench/workbench.sqlite`。需要显式指定时，将 `WORKBENCH_DATABASE_URL` 加入 MCP 配置的 `env`，例如 `sqlite://D:/SilkBridgeData/workbench.sqlite`，并确保父目录存在。

当前提供本地 stdio 接入，没有远程 HTTP MCP 入口。
