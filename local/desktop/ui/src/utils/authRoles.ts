import type { SwaggerSource } from '../api/client';

export interface AuthRole {
  id: string;
  name: string;
  header: string;
  token: string;
  mode: 'BOUND' | 'AUTHENTICATOR';
  authenticatorProfileId?: number;
  account?: string;
  callInput?: Record<string, string | number | boolean>;
  refreshedAt?: string;
  legacySourceId?: number;
  status?: 'refreshing' | 'error';
}

type RoleStorage = Pick<Storage, 'getItem' | 'setItem' | 'key' | 'length'>;
export const authRolesChanged = 'workbench-auth-roles-change';
export function authRoleStorageKey(projectId: number) { return `silkbridge:auth-roles:${projectId}`; }

function parseRoles(raw: string | null): Partial<AuthRole>[] {
  if (!raw) return [];
  const parsed: unknown = JSON.parse(raw);
  if (!Array.isArray(parsed)) throw new Error('鉴权角色数据格式无效');
  return parsed.filter(item => item && typeof item === 'object');
}

function normalize(role: Partial<AuthRole>, index: number, source?: SwaggerSource): AuthRole {
  const mode = role.mode === 'AUTHENTICATOR' ? 'AUTHENTICATOR' : 'BOUND';
  return {
    id: typeof role.id === 'string' && role.id ? role.id : `role-${source?.id ?? 'project'}-${index}`,
    name: typeof role.name === 'string' ? role.name : `角色 ${index + 1}`,
    header: typeof role.header === 'string' && role.header.trim() ? role.header : source?.authHeader || 'Authorization',
    token: typeof role.token === 'string' ? role.token : '',
    mode,
    authenticatorProfileId: role.authenticatorProfileId ?? (mode === 'AUTHENTICATOR' && source?.authenticatorType === 'JS_PLUGIN' ? source.authenticatorProfileId ?? undefined : undefined),
    account: typeof role.account === 'string' ? role.account : '',
    callInput: role.callInput && typeof role.callInput === 'object' && !Array.isArray(role.callInput) ? Object.fromEntries(Object.entries(role.callInput).filter(([, value]) => ['string', 'number', 'boolean'].includes(typeof value))) : undefined,
    refreshedAt: typeof role.refreshedAt === 'string' ? role.refreshedAt : undefined,
    legacySourceId: role.legacySourceId ?? (mode === 'AUTHENTICATOR' && source?.authenticatorType === 'SSO_TWO_STEP' ? source.id : undefined)
  };
}

// One-time migration copies all environment lists. Keep the original keys intact for rollback.
// An existing empty project list is authoritative; deleted roles must not reappear.
export function readProjectAuthRoles(projectId: number, sources: SwaggerSource[], storage: RoleStorage = localStorage): AuthRole[] {
  const current = storage.getItem(authRoleStorageKey(projectId));
  if (current !== null) return parseRoles(current).map((role, index) => normalize(role, index));
  const prefix = `swagger-translation:tokens:${projectId}`;
  const keys = new Set<string>([prefix]);
  for (let index = 0; index < storage.length; index++) {
    const key = storage.key(index);
    if (key?.startsWith(`${prefix}:`)) keys.add(key);
  }
  const roles: AuthRole[] = [];
  for (const key of keys) {
    const source = sources.find(item => String(item.id) === key.slice(prefix.length + 1));
    for (const [index, value] of parseRoles(storage.getItem(key)).entries()) {
      const role = normalize(value, index, source);
      if (roles.some(item => JSON.stringify(item) === JSON.stringify(role))) continue;
      const baseId = role.id;
      let suffix = 1;
      while (roles.some(item => item.id === role.id)) role.id = `${baseId}-migrated-${suffix++}`;
      roles.push(role);
    }
  }
  storage.setItem(authRoleStorageKey(projectId), JSON.stringify(roles));
  return roles;
}

export function saveProjectAuthRoles(projectId: number, roles: AuthRole[], storage: RoleStorage = localStorage) {
  const saved = roles.map((role, index) => normalize(role, index));
  storage.setItem(authRoleStorageKey(projectId), JSON.stringify(saved));
  if (typeof window !== 'undefined') window.dispatchEvent(new CustomEvent(authRolesChanged, { detail: projectId }));
}
