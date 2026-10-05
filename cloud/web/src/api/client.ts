import axios from 'axios';

export interface Project {
  id: number;
  name: string;
  description?: string;
  basePath?: string;
  headerFilters?: string;
  createdAt?: string;
  updatedAt?: string;
}

export interface SwaggerSource {
  id: number;
  projectId: number;
  name: string;
  url: string;
  authHeader?: string;
  enabled: boolean;
  weight?: number;
  sourceType?: 'STABLE' | 'DEV';
  cachePolicy?: 'STRICT' | 'FALLBACK' | 'OPTIONAL';
  authenticatorType?: 'NONE' | 'SSO_TWO_STEP';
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
  failCount?: number;
  lastHeartbeatAt?: string;
  lastHeartbeatStatus?: string;
  lastFetchedAt?: string;
}

export interface SourceInspectPayload {
  name?: string;
  url: string;
  authHeader?: string;
  weight?: number;
  sourceType?: 'STABLE' | 'DEV';
  cachePolicy?: 'STRICT' | 'FALLBACK' | 'OPTIONAL';
  authenticatorType?: 'NONE' | 'SSO_TWO_STEP';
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

export interface MergeRequest {
  token?: string;
  tokenHeader?: string;
  sourceIds?: number[];
}

export interface TokenResolveRequest {
  account: string;
  tokenHeader?: string;
  sourceId?: number;
}

export interface TokenResolveResponse {
  account: string;
  name: string;
  tokenHeader: string;
  token: string;
  mode: 'AUTHENTICATOR';
  refreshedAt: string;
}

export interface MergeResult {
  openapi: Record<string, unknown>;
  warnings: string[];
}

export interface DebugProxyRequest {
  sourceId: number;
  method: string;
  path: string;
  query: Record<string, string>;
  headers: Record<string, string>;
  body?: string;
}

export interface DebugProxyResponse {
  status: number;
  headers: Record<string, string[]>;
  body?: string;
}

const http = axios.create({
  baseURL: '/api',
  timeout: 30000
});

export const api = {
  async listProjects() {
    const { data } = await http.get<Project[]>('/projects');
    return data;
  },
  async createProject(payload: Partial<Project>) {
    const { data } = await http.post<Project>('/projects', payload);
    return data;
  },
  async updateProject(id: number, payload: Partial<Project>) {
    const { data } = await http.put<Project>(`/projects/${id}`, payload);
    return data;
  },
  async deleteProject(id: number) {
    await http.delete(`/projects/${id}`);
  },
  async getProject(id: number) {
    const { data } = await http.get<Project>(`/projects/${id}`);
    return data;
  },
  async listSources(projectId: number) {
    const { data } = await http.get<SwaggerSource[]>(`/projects/${projectId}/sources`);
    return data;
  },
  async heartbeatSources(projectId: number) {
    const { data } = await http.post<SwaggerSource[]>(`/projects/${projectId}/sources/heartbeat`);
    return data;
  },
  async createSource(projectId: number, payload: Partial<SwaggerSource>) {
    const { data } = await http.post<SwaggerSource>(`/projects/${projectId}/sources`, payload);
    return data;
  },
  async inspectSource(projectId: number, payload: SourceInspectPayload) {
    const { data } = await http.post<Record<string, unknown>>(`/projects/${projectId}/sources/inspect`, payload);
    return data;
  },
  async updateSource(projectId: number, sourceId: number, payload: Partial<SwaggerSource>) {
    const { data } = await http.put<SwaggerSource>(`/projects/${projectId}/sources/${sourceId}`, payload);
    return data;
  },
  async deleteSource(projectId: number, sourceId: number) {
    await http.delete(`/projects/${projectId}/sources/${sourceId}`);
  },
  async previewSource(projectId: number, sourceId: number, payload: MergeRequest) {
    const { data } = await http.post<Record<string, unknown>>(`/projects/${projectId}/sources/${sourceId}/preview`, payload);
    return data;
  },
  async mergeProject(projectId: number, payload: MergeRequest) {
    const { data } = await http.post<MergeResult>(`/projects/${projectId}/merge`, payload);
    return data;
  },
  async getSwagger2Json(projectId: number, sourceId: number, refresh = false) {
    const { data } = await http.get<Record<string, unknown>>(`/projects/${projectId}/sources/${sourceId}/swagger2-json`, {
      params: { refresh }
    });
    return data;
  },
  async getSwagger3Json(projectId: number, sourceId?: number, refresh = false) {
    const { data } = await http.get<Record<string, unknown>>(`/projects/${projectId}/swagger3-json`, {
      params: { sourceId, refresh }
    });
    return data;
  },
  async getSwagger3JsonBySource(projectId: number, sourceId: number, refresh = false) {
    const { data } = await http.get<Record<string, unknown>>(`/projects/${projectId}/swagger3-json`, {
      params: { sourceId, refresh }
    });
    return data;
  },
  async debugRequest(projectId: number, payload: DebugProxyRequest) {
    const { data } = await http.post<DebugProxyResponse>(`/projects/${projectId}/debug/request`, payload);
    return data;
  },
  async resolveAuthenticatorToken(projectId: number, payload: TokenResolveRequest) {
    const { data } = await http.post<TokenResolveResponse>(`/projects/${projectId}/authenticator/token`, payload);
    return data;
  }
};
