import { invoke } from '@tauri-apps/api/core';

export interface Project {
  id: number;
  name: string;
  icon?: string;
  description?: string;
  basePath?: string;
  headerFilters?: string;
  proxyPrefix?: string;
  createdAt?: string;
  updatedAt?: string;
}

export interface SwaggerSource {
  id: number;
  projectId: number;
  name: string;
  url: string;
  authHeader?: string;
  credentialRef?: string;
  enabled: boolean;
  routePrefix?: string;
  weight?: number;
  sourceType?: 'STABLE' | 'DEV';
  cachePolicy?: 'STRICT' | 'FALLBACK' | 'OPTIONAL';
  authenticatorType?: 'NONE' | 'SSO_TWO_STEP' | 'JS_PLUGIN';
  authenticatorProfileId?: number | null;
  ssoSessionUrl?: string;
  ssoTokenUrl?: string;
  ssoAppId?: string;
  ssoSessionAccountField?: string;
  ssoSessionAppIdField?: string;
  ssoSessionCodeJsonPath?: string;
  ssoTokenSessionCodeField?: string;
  ssoTokenAppIdField?: string;
  ssoTokenJsonPath?: string;
  cachedAt?: string;
  lastFetchStatus?: string;
  lastFetchError?: string;
  lastFetchedAt?: string;
  lastHeartbeatAt?: string;
  lastHeartbeatStatus?: string;
}

export interface SourceInspectPayload {
  name?: string;
  url: string;
  authHeader?: string;
  weight?: number;
  sourceType?: 'STABLE' | 'DEV';
  cachePolicy?: 'STRICT' | 'FALLBACK' | 'OPTIONAL';
  authenticatorType?: 'NONE' | 'SSO_TWO_STEP' | 'JS_PLUGIN';
  authenticatorProfileId?: number | null;
  ssoSessionUrl?: string;
  ssoTokenUrl?: string;
  ssoAppId?: string;
  ssoSessionAccountField?: string;
  ssoSessionAppIdField?: string;
  ssoSessionCodeJsonPath?: string;
  ssoTokenSessionCodeField?: string;
  ssoTokenAppIdField?: string;
  ssoTokenJsonPath?: string;
}

export interface ToolParameter { key: string; label: string; type: 'string' | 'number' | 'boolean' | 'secret'; required: boolean; default?: string | number | boolean | null; description?: string; configurable?: boolean; }
export interface ToolManifest { apiVersion: 1; id: string; name: string; version: string; description: string; parameters: ToolParameter[]; inputs?: ToolParameter[]; }
export interface ToolPlugin { manifest: ToolManifest; script: string; enabled: boolean; updatedAt: string; }
export interface ToolProfile { id: number; pluginId: string; name: string; params: Record<string, string | number | boolean>; secretKeys: string[]; }
export interface ToolProfilePayload { pluginId: string; name: string; params: Record<string, string | number | boolean>; clearSecrets?: string[]; }
export interface ToolOutput { result: Record<string, unknown>; }

export interface MergeRequest { token?: string; tokenHeader?: string; sourceIds?: number[]; }
export interface TokenResolveRequest { account?: string; input?: Record<string, unknown>; tokenHeader?: string; profileId?: number; sourceId?: number; }
export interface TokenResolveResponse { account: string; name: string; tokenHeader: string; token: string; mode: 'AUTHENTICATOR'; refreshedAt: string; }
export interface MergeResult { openapi: Record<string, unknown>; warnings: string[]; }
export interface DebugProxyRequest { sourceId: number; method: string; path: string; query: Record<string, string>; headers: Record<string, string>; body?: string; }
export interface DebugProxyResponse { status: number; headers: Record<string, string[]>; body?: string; }
export interface ApiFlow { id: number; projectId: number; name: string; description?: string; definitionJson: string; inputSchemaJson?: string; createdAt: string; updatedAt: string; }
export interface ApiOperation { sourceId: number; sourceName: string; method: string; path: string; operationId?: string; summary?: string; parameters: unknown[]; requestBody?: Record<string, unknown>; responses?: Record<string, unknown>; }
export interface FlowRun { id: number; flowId: number; status: string; inputJson: string; startedAt: string; finishedAt?: string; durationMs?: number; error?: string; }
export interface RuntimeConfig { listenPort: number; }

type HttpResponse<T> = { data: T };
type HttpMethod = 'GET' | 'POST' | 'PUT' | 'DELETE';

async function invokeHttp<T>(method: HttpMethod, path: string, body?: unknown): Promise<HttpResponse<T>> {
  const data = await invoke<T>('invoke_api', {
    request: { method, path: `/api/v1${path}`, body: body === undefined ? null : body }
  });
  return { data };
}

const http = {
  get: <T>(path: string) => invokeHttp<T>('GET', path),
  post: <T>(path: string, body?: unknown) => invokeHttp<T>('POST', path, body),
  put: <T>(path: string, body?: unknown) => invokeHttp<T>('PUT', path, body),
  delete: (path: string) => invokeHttp<null>('DELETE', path)
};

function sourcePayload(payload: Partial<SwaggerSource>) {
  return {
    name: payload.name,
    url: payload.url,
    // This field is a header name in the migrated UI; secret values remain in the OS credential store.
    auth_header: payload.authHeader,
    credential_ref: payload.credentialRef,
    enabled: payload.enabled,
    weight: payload.weight,
    route_prefix: payload.routePrefix,
    source_type: payload.sourceType,
    cache_policy: payload.cachePolicy,
    authenticator_type: payload.authenticatorType,
    authenticator_profile_id: payload.authenticatorType === 'JS_PLUGIN' ? payload.authenticatorProfileId : null,
    sso_session_url: payload.ssoSessionUrl,
    sso_token_url: payload.ssoTokenUrl,
    sso_app_id: payload.ssoAppId,
    sso_session_account_field: payload.ssoSessionAccountField,
    sso_session_app_id_field: payload.ssoSessionAppIdField,
    sso_session_code_json_path: payload.ssoSessionCodeJsonPath,
    sso_token_session_code_field: payload.ssoTokenSessionCodeField,
    sso_token_app_id_field: payload.ssoTokenAppIdField,
    sso_token_json_path: payload.ssoTokenJsonPath
  };
}

export const api = {
  async listToolPlugins() { return (await http.get<ToolPlugin[]>('/tools/plugins')).data; },
  async toolTemplate() { return (await http.get<{ script: string }>('/tools/plugins/template')).data.script; },
  async importToolPlugin(script: string) { return (await http.post<{ manifest: ToolManifest }>('/tools/plugins', { script })).data; },
  async setToolPluginEnabled(id: string, enabled: boolean) { await http.put(`/tools/plugins/${encodeURIComponent(id)}`, { enabled }); },
  async deleteToolPlugin(id: string) { await http.delete(`/tools/plugins/${encodeURIComponent(id)}`); },
  async listToolProfiles() { return (await http.get<ToolProfile[]>('/tools/profiles')).data; },
  async createToolProfile(payload: ToolProfilePayload) { return (await http.post<ToolProfile>('/tools/profiles', payload)).data; },
  async updateToolProfile(id: number, payload: ToolProfilePayload) { return (await http.put<ToolProfile>(`/tools/profiles/${id}`, payload)).data; },
  async deleteToolProfile(id: number) { await http.delete(`/tools/profiles/${id}`); },
  async runToolProfile(id: number, input: Record<string, unknown>) { return (await http.post<ToolOutput>(`/tools/profiles/${id}/run`, { input })).data; },

  async listProjects() {
    const { data } = await http.get<Project[]>('/projects');
    return data;
  },
  async createProject(payload: Partial<Project>) {
    const { data } = await http.post<Project>('/projects', { name: payload.name, icon: payload.icon, description: payload.description, base_path: payload.basePath, header_filters: payload.headerFilters, proxy_prefix: payload.proxyPrefix });
    return data;
  },
  async updateProject(id: number, payload: Partial<Project>) {
    const { data } = await http.put<Project>(`/projects/${id}`, { name: payload.name, icon: payload.icon, description: payload.description, base_path: payload.basePath, header_filters: payload.headerFilters, proxy_prefix: payload.proxyPrefix });
    return data;
  },
  async deleteProject(id: number) { await http.delete(`/projects/${id}`); },
  async getProject(id: number) {
    const { data } = await http.get<Project>(`/projects/${id}`);
    return data;
  },
  async getRuntimeConfig() {
    return (await http.get<RuntimeConfig>('/runtime/config')).data;
  },
  async updateRuntimeConfig(listenPort: number) {
    return (await http.put<RuntimeConfig>('/runtime/config', { listen_port: listenPort })).data;
  },
  async listSources(projectId: number) {
    const { data } = await http.get<SwaggerSource[]>(`/projects/${projectId}/sources`);
    return data;
  },
  async listOperations(projectId: number) {
    return (await http.get<ApiOperation[]>(`/projects/${projectId}/operations`)).data;
  },
  async heartbeatSources(projectId: number, sourceId?: number) {
    return (await http.post<SwaggerSource[]>(`/projects/${projectId}/sources/heartbeat${sourceId === undefined ? '' : `?sourceId=${sourceId}`}`)).data;
  },
  async createSource(projectId: number, payload: Partial<SwaggerSource>) {
    const { data } = await http.post<SwaggerSource>(`/projects/${projectId}/sources`, sourcePayload(payload));
    return data;
  },
  async inspectSource(_projectId: number, payload: SourceInspectPayload) {
    const { data } = await http.post<Record<string, unknown>>('/sources/inspect', {
      url: payload.url,
      auth_header: payload.authHeader,
      name: payload.name,
      weight: payload.weight,
      source_type: payload.sourceType,
      cache_policy: payload.cachePolicy,
      authenticator_type: payload.authenticatorType,
    authenticator_profile_id: payload.authenticatorType === 'JS_PLUGIN' ? payload.authenticatorProfileId : null,
      sso_session_url: payload.ssoSessionUrl,
      sso_token_url: payload.ssoTokenUrl,
      sso_app_id: payload.ssoAppId,
      sso_session_account_field: payload.ssoSessionAccountField,
      sso_session_app_id_field: payload.ssoSessionAppIdField,
      sso_session_code_json_path: payload.ssoSessionCodeJsonPath,
      sso_token_session_code_field: payload.ssoTokenSessionCodeField,
      sso_token_app_id_field: payload.ssoTokenAppIdField,
      sso_token_json_path: payload.ssoTokenJsonPath
    });
    return data;
  },
  async updateSource(projectId: number, sourceId: number, payload: Partial<SwaggerSource>) {
    const { data } = await http.put<SwaggerSource>(`/projects/${projectId}/sources/${sourceId}`, sourcePayload(payload));
    return data;
  },
  async deleteSource(projectId: number, sourceId: number) { await http.delete(`/projects/${projectId}/sources/${sourceId}`); },
  async previewSource(projectId: number, sourceId: number, _payload: MergeRequest) {
    await http.post(`/projects/${projectId}/sources/${sourceId}/refresh`);
    const { data } = await http.get<Record<string, unknown>>(`/projects/${projectId}/sources/${sourceId}/openapi`);
    return data;
  },
  async mergeProject(projectId: number, _payload: MergeRequest) {
    const { data } = await http.get<Record<string, unknown>>(`/projects/${projectId}/openapi`);
    return { openapi: data, warnings: Array.isArray(data['x-workbench-warnings']) ? data['x-workbench-warnings'] as string[] : [] };
  },
  async getSwagger2Json(projectId: number, sourceId: number, refresh = false) {
    if (refresh) await http.post(`/projects/${projectId}/sources/${sourceId}/refresh`);
    const { data } = await http.get<Record<string, unknown>>(`/projects/${projectId}/sources/${sourceId}/definition`);
    return data;
  },
  async getSwagger3Json(projectId: number, sourceId?: number, refresh = false) {
    if (sourceId !== undefined) {
      if (refresh) await http.post(`/projects/${projectId}/sources/${sourceId}/refresh`);
      const { data } = await http.get<Record<string, unknown>>(`/projects/${projectId}/sources/${sourceId}/openapi`);
      return data;
    }
    return (await http.get<Record<string, unknown>>(`/projects/${projectId}/openapi`)).data;
  },
  async getSwagger3JsonBySource(projectId: number, sourceId: number, refresh = false) {
    return api.getSwagger3Json(projectId, sourceId, refresh);
  },
  async debugRequest(projectId: number, payload: DebugProxyRequest) {
    const { data } = await http.post<DebugProxyResponse>(`/projects/${projectId}/debug/request`, payload);
    return data;
  },
  async resolveAuthenticatorToken(projectId: number, payload: TokenResolveRequest): Promise<TokenResolveResponse> {
    const { data } = await http.post<TokenResolveResponse>(`/projects/${projectId}/authenticator/token`, payload);
    return data;
  },
  async listFlows(projectId: number) {
    return (await http.get<ApiFlow[]>(`/projects/${projectId}/flows`)).data;
  },
  async createFlow(projectId: number, payload: { name: string; description?: string; definition: unknown; inputSchema?: unknown }) {
    return (await http.post<ApiFlow>(`/projects/${projectId}/flows`, {
      name: payload.name,
      description: payload.description,
      definition: payload.definition,
      input_schema: payload.inputSchema
    })).data;
  },
  async updateFlow(projectId: number, flowId: number, payload: { name: string; description?: string; definition: unknown; inputSchema?: unknown }) {
    return (await http.put<ApiFlow>(`/projects/${projectId}/flows/${flowId}`, {
      name: payload.name,
      description: payload.description,
      definition: payload.definition,
      input_schema: payload.inputSchema
    })).data;
  },
  async deleteFlow(projectId: number, flowId: number) {
    await http.delete(`/projects/${projectId}/flows/${flowId}`);
  },
  async validateFlow(projectId: number, flowId: number) {
    return (await http.post<{ valid: boolean; errors: string[] }>(`/projects/${projectId}/flows/${flowId}/validate`)).data;
  },
  async runFlow(projectId: number, flowId: number, input: unknown) {
    return (await http.post<{ run: FlowRun; nodes: Record<string, unknown>[] }>(`/projects/${projectId}/flows/${flowId}/runs`, { input })).data;
  },
  async listFlowRuns(projectId: number, flowId: number) {
    return (await http.get<FlowRun[]>(`/projects/${projectId}/flows/${flowId}/runs`)).data;
  },
  async getFlowRun(projectId: number, runId: number) {
    return (await http.get<{ run: FlowRun; nodes: Record<string, unknown>[] }>(`/projects/${projectId}/flow-runs/${runId}`)).data;
  },
  async listFlowWorkspaceVariables(projectId: number) {
    return (await http.get<Record<string, unknown>>(`/projects/${projectId}/flow-workspace/variables`)).data;
  },
  async clearFlowWorkspaceVariables(projectId: number) {
    await http.delete(`/projects/${projectId}/flow-workspace/variables`);
  }
};
