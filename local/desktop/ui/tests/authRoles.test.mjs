import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import { legacySsoPlugin } from '../src/utils/legacySsoPlugin.ts';
import { authRoleStorageKey, readProjectAuthRoles, saveProjectAuthRoles } from '../src/utils/authRoles.ts';

class MemoryStorage {
  entries = new Map();
  get length() { return this.entries.size; }
  key(index) { return [...this.entries.keys()][index] ?? null; }
  getItem(key) { return this.entries.get(key) ?? null; }
  setItem(key, value) { this.entries.set(key, value); }
}
const sources = [
  { id: 10, authHeader: 'ktoken', authenticatorType: 'JS_PLUGIN', authenticatorProfileId: 2 },
  { id: 20, authHeader: 'Authorization', authenticatorType: 'JS_PLUGIN', authenticatorProfileId: 3 }
];
const role = (overrides = {}) => ({ id: 'role-1', name: '管理员', token: 'fixture-token', mode: 'AUTHENTICATOR', account: 'fixture-user', ...overrides });

test('merges all environment roles, preserving tokens, IDs where possible and independent schemes', () => {
  const storage = new MemoryStorage();
  const first = JSON.stringify([role()]);
  storage.setItem('swagger-translation:tokens:1:10', first);
  storage.setItem('swagger-translation:tokens:1:20', JSON.stringify([role({ token: 'fixture-other' })]));
  storage.setItem('swagger-translation:tokens:2:10', JSON.stringify([role({ token: 'different-project' })]));
  const roles = readProjectAuthRoles(1, sources, storage);
  assert.equal(roles.length, 2);
  assert.deepEqual(roles.map(item => item.authenticatorProfileId), [2, 3]);
  assert.deepEqual(roles.map(item => item.token), ['fixture-token', 'fixture-other']);
  assert.equal(new Set(roles.map(item => item.id)).size, 2);
  assert.equal(roles[0].id, 'role-1');
  assert.equal(storage.getItem('swagger-translation:tokens:1:10'), first);
  assert.deepEqual(readProjectAuthRoles(1, sources.toReversed(), storage), roles);
});

test('saving an empty project list prevents legacy roles reappearing', () => {
  const storage = new MemoryStorage();
  storage.setItem('swagger-translation:tokens:1:10', JSON.stringify([role()]));
  readProjectAuthRoles(1, sources, storage);
  saveProjectAuthRoles(1, [], storage);
  assert.deepEqual(readProjectAuthRoles(1, sources, storage), []);
});

test('project roles keep plugin choice and declared call values independently of environment changes', () => {
  const storage = new MemoryStorage();
  saveProjectAuthRoles(1, [role({ authenticatorProfileId: 3, callInput: { region: 7, enabled: false }, status: 'refreshing' })], storage);
  const stored = readProjectAuthRoles(1, [], storage)[0];
  assert.equal(stored.authenticatorProfileId, 3);
  assert.deepEqual(stored.callInput, { region: 7, enabled: false });
  assert.equal(stored.status, undefined);
  assert.equal(readProjectAuthRoles(1, sources, storage)[0].id, stored.id);
});

test('invalid legacy data is left intact and migration does not silently replace it with an empty list', () => {
  const storage = new MemoryStorage();
  storage.setItem('swagger-translation:tokens:1:10', '{broken');
  assert.throws(() => readProjectAuthRoles(1, sources, storage));
  assert.equal(storage.getItem(authRoleStorageKey(1)), null);
  assert.equal(storage.getItem('swagger-translation:tokens:1:10'), '{broken');
});

test('no implicit role is created and legacy SSO roles retain migration provenance', () => {
  const storage = new MemoryStorage();
  assert.deepEqual(readProjectAuthRoles(1, [], storage), []);
  storage.setItem('swagger-translation:tokens:2:20', JSON.stringify([role()]));
  const roles = readProjectAuthRoles(2, [{ id: 20, authenticatorType: 'SSO_TWO_STEP' }], storage);
  assert.equal(roles[0].legacySourceId, 20);
  assert.equal(roles[0].account, 'fixture-user');
});

test('legacy SSO custom protocol fields survive migration without changing the stock sample', async () => {
  const template = readFileSync(new URL('../../../plugins/sso-two-step.js', import.meta.url), 'utf8');
  const source = { id: 9, name: "legacy 'quoted'", ssoSessionAccountField: "user'id", ssoTokenJsonPath: 'data.authToken' };
  const { id, script } = legacySsoPlugin(template, 1, source);
  const context = {};
  runInNewContext(script, context);
  assert.equal(context.plugin.id, id);
  assert.equal(context.plugin.name, "legacy 'quoted' SSO（迁移）");
  const parameters = Object.fromEntries(context.plugin.parameters.map(field => [field.key, field.default]));
  assert.equal(parameters.sessionAccountField, "user'id");
  assert.equal(parameters.tokenPath, 'data.authToken');
  const requests = [];
  const result = await context.plugin.execute({ params: { ...parameters, sessionUrl: '/session', tokenUrl: '/token', appId: 'fixture' }, input: { account: 'fixture-user' }, http: { request: async request => {
    requests.push(request);
    return requests.length === 1 ? { json: { sessionCode: 'fixture-code' } } : { json: { data: { authToken: 'fixture-token' } } };
  } } });
  assert.equal(requests[0].query["user'id"], 'fixture-user');
  assert.equal(result.token, 'fixture-token');
  assert.match(template, /id: 'sso-two-step'/);
});
