// A general data-processing tool using the same API as the SSO authenticator.
globalThis.plugin = {
  apiVersion: 1,
  id: 'data-process-example',
  name: '数据处理样例',
  version: '1.0.0',
  description: '清理名称并按配置倍率计算金额，用于演示 result 字段取值。',
  parameters: [{ key: 'factor', label: '倍率', type: 'number', default: 1 }],
  execute({ input, params }) {
    const amount = Number(input.amount);
    if (!Number.isFinite(amount)) throw new Error('amount 必须为数字');
    return { name: String(input.name || '').trim(), amount: amount * params.factor, valid: true };
  }
};
