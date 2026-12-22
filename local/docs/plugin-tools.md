# JS 插件工具与认证器（v1）

本地端内置 QuickJS，不依赖 Node.js、Java 或 Python 运行插件。认证器是通用工具的一个用途：统一执行 `input + params → result`，认证适配层从 `result.token` 取得 Token。云端认证器未改动。

## 在桌面端使用

1. 进入项目设置 → **认证器管理**。首次启动自动安装“两阶段 SSO”样例。
2. 可以导入 `.js` / `.mjs`，或点击“粘贴代码”后校验并导入。同 ID 导入会热更新代码，已有参数方案保留；不兼容的参数 Schema 更新会拒绝。
3. 选中插件，新建命名参数方案。同插件可以配置测试环境、生产环境、不同应用等多套参数；这些方案在本地应用中全局复用。
4. 输入 JSON 对象，点击“保存并运行”，查看 `{ "result": { ... } }`。两阶段 SSO 输入为 `{ "account": "测试账号" }`。
5. 进入 **授权认证**，添加项目角色，为角色选择固定 Token 或 `插件名称 / 方案名称`，填写声明的外部调用输入，运行认证器取得 Token 后点击“保存角色”。头部栏角色下拉立即更新，切换环境保留角色选择和其授权配置。环境管理不再选择认证器或参数方案。

插件停用后，所有新调用立即拒绝；正在执行的调用按启动时的代码和参数完成。删除已被环境或流程引用的方案会被拒绝。更新代码无需重启应用。

桌面首次读取角色时，将旧项目与各环境的角色列表复制到项目级存储 `silkbridge:auth-roles:<projectId>`，保留名称、Token、账号和原方案选择；重名 ID 会分配独立 ID。旧 `swagger-translation:tokens:*` 键保留作兼容备份，新列表一旦存在（包括空列表），不会再次恢复已删除角色。打开项目设置后，旧 SSO 角色转换为独立插件与方案，保留自定义协议字段为插件固定默认值；新角色保存成功后再解除旧来源绑定。原来源字段、凭据键和 v1 备份结构保持兼容。配置不完整时保留旧绑定，等待用户选择有效方案。角色仍是桌面本地设置，不在 SQLite 或 v1 项目备份中；旧来源绑定仅供兼容客户端读取，不再用于桌面角色刷新。

## 插件协议

单个自包含 UTF-8 JS 文件声明 `globalThis.plugin`。也接受文件开头的 `export default { ... }` 形式；不提供依赖模块加载。

```js
globalThis.plugin = {
  apiVersion: 1,
  id: 'multiply',               // 同 ID 导入表示替换插件
  name: '金额计算',
  version: '1.0.0',
  description: '按方案中的倍率计算金额',
  parameters: [
    { key: 'factor', label: '倍率', type: 'number', required: true, default: 2 }
  ],
  async execute({ input, params, http }) {
    return { amount: Number(input.amount) * params.factor };
  }
};
```

`execute` 返回对象本身，不需再次包装 `result`。输入 `{ "amount": 3 }`，执行器返回 `{ "result": { "amount": 6 } }`。既支持同步函数，也支持 async/await。拒绝数组、null、字符串等非对象返回值。

试运行界面统一完整展示返回对象，不按 token 等字段名称做遮挡或增加专用开关。输入框名称、类型和必填标记来自插件声明，未声明 inputs 时使用通用 JSON 输入。参数方案用名称识别，界面不展示内部方案 ID。

参数 key 唯一，只允许字母、数字、下划线、短横线；禁止 `__proto__`、`constructor`、`prototype`。参数声明支持：

| 字段 | 含义 |
| --- | --- |
| `key` / `label` | 程序名 / 表单标题 |
| `type` | `string`、`number`、`boolean`、`secret` |
| `required` | 是否必填；false、0 都是有效值 |
| `default` | 非 secret 参数的同类型默认值 |
| `description` | 参数提示 |

secret 参数写入现有系统凭据服务，SQLite 只存引用。读回方案不返回 secret 内容；编辑时留空保留，勾选“清除此凭据”才会删除。复制方案需要重新填写 secret 参数。插件代码自身不能访问系统凭据库，只能收到所属方案解析后的参数。

参数还可声明 `configurable: false`（默认 true），表示插件固定协议值：必须提供有效 default，不显示在参数方案表单中，方案 API 也拒绝覆盖它。两阶段 SSO 1.1.0 将账号 Query 键、App ID Header、Session Code 与 Token 响应路径等六项固定在插件声明中，方案只显示 Session URL、Token URL 与 App ID。原方案使用相同默认协议时可以直接热更新；自定义协议值不一致时会拒绝更新，需保留相应自定义插件。旧环境字段与其执行兼容仍保留。

### 外部调用输入

`parameters` 是长期保存的方案配置；`inputs` 是每次执行时由使用者提供的对象字段。SSO 1.2.0 声明必填 `account`，选中方案后在授权认证角色、管理页试运行及 TOOL 节点中生成“外部输入”字段：

```js
inputs: [
  { key: 'account', label: '授权账号', type: 'string', required: true,
    description: '使用认证器时填写，不写入参数方案' }
],
async execute({ params, input, http }) { /* 使用 input.account */ }
```

输入声明与参数使用相同的 key、label、type、required、default、description 规则，两个作用域的 key 可以相同。执行器在调用前补默认值并校验必填、类型及未知字段；0 和 false 是有效输入。未声明 inputs 的旧 v1 插件仍接受 JSON 对象输入。调用值不会写入插件参数方案或环境配置；试运行、无 Schema 的 JSON 输入及 secret 调用输入只保留在界面内存。角色可以保存声明为非 secret 的调用值，并保留旧 account 存储语义；secret 调用输入不写入角色存储。TOOL 输入可用变量表达式，在解析后做类型校验。

认证 Token 接口新增 `{profileId, input: {...}, tokenHeader}`，直接按角色选择的参数方案执行，不需要任何环境或 sourceId。旧 `{sourceId, input: {...}, tokenHeader}` 和 `{sourceId, account, tokenHeader}` 继续兼容未解除绑定的来源。

### HTTP 能力

```js
const response = await http.request({
  url: params.url,
  method: 'POST',                 // 默认 GET
  query: { account: input.account },
  headers: { 'X-App-Id': params.appId },
  body: { password: params.password }
});
return { token: response.json.data.token, tokenHeader: 'Authorization' };
```

响应包含 `status`、`json`、`text`。字符串 body 原样发送；对象等 JSON body 自动设置 JSON Content-Type。仅允许 HTTP/HTTPS；非成功状态、网络错误和超时会使请求失败。不要在源码内写实际凭据。

每次插件执行独立上下文，32 MiB JS 内存、512 KiB 栈、30 秒总时限、至多 10 次请求、单次请求 10 秒超时。代码最多 256 KiB，input 和参数各最多 64 KiB，响应和 result 最多 1 MiB。导入校验不提供 HTTP，限时 1 秒；声明应避免顶层网络或长时间计算。没有文件、系统命令、DOM、Node.js 模块或外部依赖加载。流程中的 `CODE_RUN` 是另一条受限执行路径，使用 2 秒 QuickJS 上限，不提供网络或文件系统 API。插件运行异常仍不回传任意 JS 抛出的文字，以免把响应或密码带入错误记录。

## 流程中取值

流程编辑器可以新增 `TOOL` 节点，选择参数方案，应用配置后保存。input 内沿用变量表达式。

```json
{
  "id": "calculate",
  "type": "TOOL",
  "config": {
    "profileId": 1,
    "input": { "amount": "${input.amount}" },
    "assign": "vars.calculation"
  }
}
```

下游使用 `${nodes.calculate.result.amount}`，指定 assign 后也可使用 `${vars.calculation.result.amount}`。运行记录保留 result 对象，可能包含 Token 或业务数据，按本地执行记录管理。

保存流程时服务端写入 `profileBinding` 稳定身份；运行时校验身份，备份导入也按身份定位，不会因数字 ID 碰巧相同而误用其他方案。方案改名不影响绑定。

## API（本地 `/api/v1`）

| 方法 / 路径 | 请求 / 行为 |
| --- | --- |
| GET `/tools/plugins` | 元信息、脚本、启用状态 |
| POST `/tools/plugins` | `{ "script": "..." }`，校验并导入或热更新 |
| GET `/tools/plugins/template` | SSO 样例源码 |
| PUT `/tools/plugins/{id}` | `{ "enabled": false }` |
| DELETE `/tools/plugins/{id}` | 删除无方案引用的插件 |
| GET `/tools/profiles` | 非 secret 参数和 secretKeys |
| POST `/tools/profiles` | `{ "pluginId": "...", "name": "...", "params": { ... } }` |
| PUT `/tools/profiles/{id}` | 同上；可选 `clearSecrets` 列表 |
| DELETE `/tools/profiles/{id}` | 无环境 / 流程引用时删除，清理凭据 |
| POST `/tools/profiles/{id}/run` | `{ "input": { ... } }` → `{ "result": { ... } }` |

环境沿用原 source API，新增 `authenticator_type: "JS_PLUGIN"` 和 `authenticator_profile_id`。TokenResolve API 的原 token、tokenHeader 等字段仍保留，并额外返回 result。

## 样例与验证

- [两阶段 SSO](../plugins/sso-two-step.js)：原认证流程的九个配置项声明为参数。
- [数据处理](../plugins/data-process.js)：不访问网络，展示对象返回及 result 取值。
- [调试 skill](../../skill/silkbridge-plugin-debug/SKILL.md)：可重复的隔离测试。

```powershell
cargo test --manifest-path local/Cargo.toml --locked --offline
python skill/silkbridge-plugin-debug/scripts/smoke_plugin.py --repo .
```

Smoke 脚本使用独立临时 SQLite、随机回环端口与模拟 SSO，校验两套方案、热更新、环境认证与 TOOL 下游取值，不接触桌面数据库。自定义测试使用 `--plugin`、`--params`、`--input` 指定文件；实际请求以插件与所给参数为准。

旧 v1 项目备份格式、凭据服务键及桌面标识不变。插件源码可单独导出 JS；该备份不包含插件、参数方案、secret 或环境的插件选择。跨数据库恢复带 TOOL 的流程需要原方案身份，缺失时在写入前拒绝恢复，需重新配置 / 绑定；完整插件与参数方案的跨库备份尚未提供。
