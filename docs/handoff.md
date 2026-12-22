# 维护入口

仓库主分支为 [main](https://github.com/RicostTempest/SilkBridge)。首次开发请从 [快速开始](../README.md#快速开始) 选择需要运行的组件。

- 修改跨端行为前，先阅读 [架构说明](architecture.md) 和 [协议设计](../contracts/README.md)。
- 排查已有数据时，先核对 CLI、桌面端及 MCP 使用的数据库路径。保留已发布的 SQLx 迁移文件原始字节。
- [迁移基线](migration-baseline.json) 和 [验证记录](validation.md) 用于追溯迁移历史。当前功能以各组件源码和测试为准。
