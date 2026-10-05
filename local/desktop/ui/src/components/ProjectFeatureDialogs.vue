<template>
  <el-dialog v-model="environmentVisible" title="环境管理" width="900px" append-to-body>
    <div class="feature-toolbar">
      <span class="feature-help">配置当前项目的 Swagger 环境、访问地址和缓存策略。</span>
      <div class="feature-actions">
        <el-button :icon="RefreshCw" circle title="刷新环境" aria-label="刷新环境" :loading="environmentLoading" @click="loadEnvironments" />
        <el-button type="primary" @click="addEnvironment"><Plus :size="15" />添加环境</el-button>
      </div>
    </div>
    <div v-loading="environmentLoading" class="feature-list">
      <article v-for="(environment, index) in environments" :key="environment.localId" class="feature-card">
        <div class="feature-card-head">
          <el-input v-model="environment.name" :placeholder="`环境 ${index + 1}`" />
          <div class="feature-card-head-actions">
            <el-switch v-model="environment.enabled" active-text="启用" />
            <el-button :icon="Minus" circle title="删除环境" aria-label="删除环境" @click="removeEnvironment(environment)" />
          </div>
        </div>
        <div class="feature-grid">
          <label><span>Swagger 地址</span><el-input v-model="environment.url" placeholder="http://host/v2/api-docs" /></label>
          <label><span>Token Header</span><el-input v-model="environment.authHeader" placeholder="Authorization" /></label>
          <label><span>环境类型</span><el-select v-model="environment.sourceType" @change="syncCachePolicy(environment)"><el-option label="服务器" value="STABLE" /><el-option label="研发本地" value="DEV" /></el-select></label>
          <label><span>缓存策略</span><el-select v-model="environment.cachePolicy"><el-option label="严格实时" value="STRICT" :disabled="environment.sourceType === 'DEV'" /><el-option label="失败用缓存" value="FALLBACK" /><el-option label="失败跳过" value="OPTIONAL" /></el-select></label>
        </div>
        <div class="feature-card-foot">
          <el-tag v-if="environment.message" :type="environment.status === 'error' ? 'danger' : environment.status === 'ok' ? 'success' : 'warning'" effect="plain">{{ environment.message }}</el-tag>
          <span></span>
          <el-button :loading="environment.status === 'checking'" @click="checkEnvironment(environment)">测试连接</el-button>
          <el-button type="primary" :loading="environment.status === 'saving'" @click="saveEnvironment(environment)">保存</el-button>
        </div>
      </article>
      <el-empty v-if="!environmentLoading && !environments.length" description="还没有配置环境" />
    </div>
  </el-dialog>

  <el-dialog v-model="headerVisible" title="请求过滤" width="900px" append-to-body>
    <p class="feature-help">使用 header.version、body.data.test 这类路径定位请求预览内容。</p>
    <RequestFilterTable v-model="requestFilters" />
    <template #footer>
      <el-button @click="headerVisible = false">取消</el-button>
      <el-button type="primary" :loading="headerSaving" @click="saveHeaders">保存过滤规则</el-button>
    </template>
  </el-dialog>

  <el-dialog v-model="authVisible" title="鉴权配置" width="760px" append-to-body>
    <div class="feature-toolbar">
      <span class="feature-help">维护当前项目的访问角色和 Token。</span>
      <el-button type="primary" @click="addToken"><Plus :size="15" />添加角色</el-button>
    </div>
    <div class="feature-list">
      <article v-for="profile in tokenProfiles" :key="profile.id" class="feature-card auth-card">
        <div class="feature-card-head">
          <el-input v-model="profile.name" placeholder="角色名称" />
          <div class="feature-card-head-actions"><el-switch v-model="profile.isDefault" active-text="默认" @change="setDefault(profile)" /><el-button :icon="Minus" circle title="删除角色" aria-label="删除角色" @click="removeToken(profile)" /></div>
        </div>
        <div class="feature-grid">
          <label><span>Token Header</span><el-input v-model="profile.header" placeholder="Authorization" /></label>
          <label><span>Token 值</span><el-input v-model="profile.token" type="password" show-password placeholder="输入 Token" /></label>
        </div>
      </article>
      <el-empty v-if="!tokenProfiles.length" description="还没有鉴权角色" />
    </div>
    <template #footer>
      <el-button @click="authVisible = false">取消</el-button>
      <el-button type="primary" :loading="authSaving" @click="saveTokens">保存鉴权配置</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { ElMessage } from 'element-plus';
import { Minus, Plus, RefreshCw } from 'lucide-vue-next';
import { api, type Project, type SwaggerSource } from '../api/client';
import { createUuid } from '../utils/uuid';
import RequestFilterTable from './RequestFilterTable.vue';
import { normalizeRequestFilterPath, normalizeRequestFilters, parseRequestFilters, serializeRequestFilters, type RequestFilter } from '../utils/requestFilters';

interface Props { project: Project | null; environment: boolean; headers: boolean; auth: boolean; }
interface EnvironmentDraft { localId: string; id?: number; name: string; url: string; authHeader: string; sourceType: 'STABLE' | 'DEV'; cachePolicy: 'STRICT' | 'FALLBACK' | 'OPTIONAL'; enabled: boolean; status?: 'checking' | 'saving' | 'ok' | 'error'; message?: string; }
interface TokenProfile { id: string; name: string; header: string; token: string; isDefault: boolean; }

const props = defineProps<Props>();
const emit = defineEmits<{ 'update:environment': [value: boolean]; 'update:headers': [value: boolean]; 'update:auth': [value: boolean] }>();
const environmentVisible = computed({ get: () => props.environment, set: (value) => emit('update:environment', value) });
const headerVisible = computed({ get: () => props.headers, set: (value) => emit('update:headers', value) });
const authVisible = computed({ get: () => props.auth, set: (value) => emit('update:auth', value) });
const environmentLoading = ref(false);
const headerSaving = ref(false);
const authSaving = ref(false);
const environments = ref<EnvironmentDraft[]>([]);
const requestFilters = ref<RequestFilter[]>([]);
const tokenProfiles = ref<TokenProfile[]>([]);

watch(() => props.environment, (visible) => { if (visible) void loadEnvironments(); });
watch(() => props.headers, (visible) => { if (visible) void loadHeaders(); });
watch(() => props.auth, (visible) => { if (visible) loadTokens(); });

function toDraft(source: SwaggerSource): EnvironmentDraft { return { localId: `saved-${source.id}`, id: source.id, name: source.name, url: source.url, authHeader: source.authHeader || '', sourceType: source.sourceType === 'DEV' ? 'DEV' : 'STABLE', cachePolicy: source.cachePolicy === 'FALLBACK' || source.cachePolicy === 'OPTIONAL' ? source.cachePolicy : 'STRICT', enabled: source.enabled, message: source.lastFetchError || (source.cachedAt ? `已缓存 ${source.cachedAt}` : '') }; }
async function loadEnvironments() { if (!props.project) return; environmentLoading.value = true; try { environments.value = (await api.listSources(props.project.id)).map(toDraft); } finally { environmentLoading.value = false; } }
function addEnvironment() { environments.value.push({ localId: createUuid(), name: '', url: '', authHeader: 'Authorization', sourceType: 'STABLE', cachePolicy: 'STRICT', enabled: true }); }
function syncCachePolicy(environment: EnvironmentDraft) { if (environment.sourceType === 'DEV' && environment.cachePolicy === 'STRICT') environment.cachePolicy = 'FALLBACK'; }
async function removeEnvironment(environment: EnvironmentDraft) {
  if (props.project && environment.id) {
    try { await api.deleteSource(props.project.id, environment.id); } catch (error) { ElMessage.error(error instanceof Error ? error.message : String(error)); return; }
  }
  environments.value = environments.value.filter((item) => item.localId !== environment.localId);
}
async function saveEnvironment(environment: EnvironmentDraft) { if (!props.project || !environment.name.trim() || !environment.url.trim()) { ElMessage.warning('请填写环境名称和 Swagger 地址'); return; } environment.status = 'saving'; try { const payload = { name: environment.name, url: environment.url, authHeader: environment.authHeader, sourceType: environment.sourceType, cachePolicy: environment.cachePolicy, enabled: environment.enabled }; if (environment.id) await api.updateSource(props.project.id, environment.id, payload); else { const saved = await api.createSource(props.project.id, payload); environment.id = saved.id; environment.localId = `saved-${saved.id}`; } environment.status = 'ok'; environment.message = '环境配置已保存'; } catch (error) { environment.status = 'error'; environment.message = error instanceof Error ? error.message : String(error); } }
async function checkEnvironment(environment: EnvironmentDraft) { if (!props.project || !environment.id) { ElMessage.info('请先保存环境，再测试连接'); return; } environment.status = 'checking'; try { const result = await api.previewSource(props.project.id, environment.id, { tokenHeader: environment.authHeader || 'Authorization' }); environment.status = 'ok'; environment.message = `检测到 ${countOperations(result)} 个接口`; } catch (error) { environment.status = 'error'; environment.message = error instanceof Error ? error.message : String(error); } }
async function loadHeaders() { if (!props.project) return; const project = await api.getProject(props.project.id); requestFilters.value = parseRequestFilters(project.headerFilters); }
async function saveHeaders() {
  if (!props.project) return;
  if (requestFilters.value.some((rule) => !normalizeRequestFilterPath(rule.path))) { ElMessage.warning('过滤路径必须包含范围和字段'); return; }
  const normalized = normalizeRequestFilters(requestFilters.value);
  if (normalized.length !== requestFilters.value.length) { ElMessage.warning('过滤路径不能重复'); return; }
  headerSaving.value = true;
  try {
    await api.updateProject(props.project.id, { headerFilters: serializeRequestFilters(normalized) });
    const persistedProject = await api.getProject(props.project.id);
    requestFilters.value = parseRequestFilters(persistedProject.headerFilters);
    window.dispatchEvent(new CustomEvent('workbench-request-filters-change', { detail: requestFilters.value }));
    ElMessage.success('请求过滤已保存');
    headerVisible.value = false;
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '请求过滤保存失败');
  } finally { headerSaving.value = false; }
}
function tokenKey() { return props.project ? `swagger-translation:tokens:${props.project.id}` : ''; }
function loadTokens() { if (!props.project) return; try { const parsed = JSON.parse(localStorage.getItem(tokenKey()) || '[]') as TokenProfile[]; tokenProfiles.value = Array.isArray(parsed) ? parsed : []; } catch { tokenProfiles.value = []; } if (!tokenProfiles.value.length) addToken(); }
function addToken() { tokenProfiles.value.push({ id: createUuid(), name: tokenProfiles.value.length ? `角色 ${tokenProfiles.value.length + 1}` : '默认角色', header: 'Authorization', token: '', isDefault: tokenProfiles.value.length === 0 }); }
function removeToken(profile: TokenProfile) { tokenProfiles.value = tokenProfiles.value.filter((item) => item.id !== profile.id); if (profile.isDefault && tokenProfiles.value[0]) tokenProfiles.value[0].isDefault = true; }
function setDefault(profile: TokenProfile) { tokenProfiles.value.forEach((item) => { item.isDefault = item.id === profile.id; }); }
async function saveTokens() { if (!props.project) return; authSaving.value = true; try { localStorage.setItem(tokenKey(), JSON.stringify(tokenProfiles.value)); ElMessage.success('鉴权配置已保存'); authVisible.value = false; } finally { authSaving.value = false; } }
function countOperations(value: Record<string, unknown>) { const paths = value.paths && typeof value.paths === 'object' ? value.paths as Record<string, unknown> : {}; return Object.values(paths).reduce<number>((total, item) => total + (item && typeof item === 'object' ? Object.keys(item).filter((key) => ['get', 'post', 'put', 'delete', 'patch', 'head', 'options', 'trace'].includes(key)).length : 0), 0); }
</script>

<style scoped>
.feature-toolbar, .feature-card-head, .feature-card-foot { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.feature-help { color: var(--text-muted); font-size: 12px; }
.feature-actions, .feature-card-head-actions { display: flex; align-items: center; gap: 8px; }
.feature-list { display: grid; gap: 12px; max-height: 56vh; overflow: auto; }
.feature-card { display: grid; gap: 12px; padding: 14px; border: 1px solid var(--border-default); border-radius: 8px; background: #fff; }
.feature-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.feature-grid label { display: grid; gap: 5px; color: var(--text-secondary); font-size: 12px; }
.feature-card-foot { justify-content: flex-end; }
.feature-card-foot > :first-child { margin-right: auto; }
.header-filter-select { width: 100%; margin-top: 14px; }
@media (max-width: 680px) { .feature-grid { grid-template-columns: 1fr; } }
</style>
