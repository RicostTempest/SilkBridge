// SilkBridge Authenticator API v1. Import this file or paste it in Authenticator Management.
globalThis.plugin = {
  apiVersion: 1,
  id: 'sso-two-step',
  name: '两阶段 SSO',
  version: '1.2.0',
  description: '先获取 Session Code，再换取 Token。每套参数方案可用于多个环境。',
  inputs: [
    { key: 'account', label: '授权账号', type: 'string', required: true, description: '调用认证器时填写，例如测试账号；不保存在参数方案中' }
  ],
  parameters: [
    { key: 'sessionUrl', label: 'Session URL', type: 'string', required: true },
    { key: 'tokenUrl', label: 'Token URL', type: 'string', required: true },
    { key: 'appId', label: 'App ID', type: 'string', required: true },
    // Protocol constants stay in the plugin. Only URLs and App ID are scheme settings.
    { key: 'sessionAccountField', label: 'Session 账号 Query 参数', type: 'string', default: 'userId', configurable: false },
    { key: 'sessionAppField', label: 'Session App ID Header', type: 'string', default: 'sso_app', configurable: false },
    { key: 'sessionCodePath', label: 'Session Code 响应路径', type: 'string', default: 'sessionCode', configurable: false },
    { key: 'tokenSessionField', label: 'Token Code Query 参数', type: 'string', default: 'sessionCode', configurable: false },
    { key: 'tokenAppField', label: 'Token App ID Header', type: 'string', default: 'sso_app', configurable: false },
    { key: 'tokenPath', label: 'Token 响应路径', type: 'string', default: 'token', configurable: false }
  ],
  async execute({ params, input, http }) {
    const account = String(input.account || '');
    if (!account.trim()) throw new Error('请填写授权账号');
    const read = (data, path) => path.split('.').reduce((value, key) => value?.[key], data);
    const session = await http.request({
      url: params.sessionUrl, method: 'POST',
      query: { [params.sessionAccountField]: account },
      headers: { [params.sessionAppField]: params.appId }
    });
    const code = read(session.json, params.sessionCodePath);
    if (code === null || code === undefined || String(code).trim() === '') throw new Error('未取得 Session Code');
    const result = await http.request({
      url: params.tokenUrl, method: 'POST',
      query: { [params.tokenSessionField]: String(code) },
      headers: { [params.tokenAppField]: params.appId }
    });
    const token = read(result.json, params.tokenPath);
    if (token === null || token === undefined) throw new Error('未取得 Token');
    return { token: String(token), name: account };
  }
};
