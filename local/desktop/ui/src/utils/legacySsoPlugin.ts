import type { SwaggerSource } from '../api/client';

// Used only for migration of the previous environment-bound SSO contract.
// Preserve custom protocol mechanics as fixed defaults in a separate imported plugin.
export function legacySsoPlugin(template: string, projectId: number, source: SwaggerSource) {
  const id = `legacy-sso-${projectId}-${source.id}`;
  let script = template.replace("id: 'sso-two-step'", `id: '${id}'`).replace("name: '两阶段 SSO'", `name: ${JSON.stringify(`${source.name} SSO（迁移）`)}`);
  const protocol: Record<string, string> = {
    sessionAccountField: source.ssoSessionAccountField || 'userId', sessionAppField: source.ssoSessionAppIdField || 'sso_app',
    sessionCodePath: source.ssoSessionCodeJsonPath || 'sessionCode', tokenSessionField: source.ssoTokenSessionCodeField || 'sessionCode',
    tokenAppField: source.ssoTokenAppIdField || 'sso_app', tokenPath: source.ssoTokenJsonPath || 'token'
  };
  for (const [key, value] of Object.entries(protocol)) {
    const pattern = new RegExp(`(key: '${key}'[^\n]*default: )'[^']*'`);
    if (!pattern.test(script)) throw new Error('原 SSO 协议迁移失败，请重新选择参数方案');
    script = script.replace(pattern, (_match, prefix) => prefix + JSON.stringify(value));
  }
  return { id, script };
}
