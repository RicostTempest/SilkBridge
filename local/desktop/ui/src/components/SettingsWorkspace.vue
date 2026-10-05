<template>
  <section v-if="visible" class="settings-workspace" aria-label="项目设置">
    <div class="settings-workspace-body">
      <nav class="settings-workspace-nav" aria-label="设置菜单">
        <button v-for="item in menu" :key="item.key" type="button" :class="{ active: section === item.key }" @click="section = item.key">
          <component :is="item.icon" :size="15" /><span>{{ item.label }}</span>
        </button>
      </nav>
      <main class="settings-workspace-content">
        <div class="settings-section-scroll">
        <template v-if="section === 'base'">
          <div class="settings-section-heading"><div><h2>基本设置</h2></div></div>
          <el-empty v-if="!project" description="当前没有打开项目，请先从项目管理中选择项目" />
          <div v-else class="project-basic-settings">
            <h3>基本信息</h3>
            <div class="project-basic-card">
              <div class="project-basic-row">
                <span class="project-basic-label">项目图标</span>
                <span class="project-basic-value"><span class="project-basic-icon" :class="`tone-${selectedIcon.tone}`"><component :is="selectedIcon.icon" :size="19" /></span></span>
                <el-button text type="primary" @click="openBaseEditor('icon')">编辑</el-button>
              </div>
              <div class="project-basic-row"><span class="project-basic-label">项目名称</span><span class="project-basic-value">{{ form.name || '未命名项目' }}</span><el-button text type="primary" @click="openBaseEditor('name')">编辑</el-button></div>
              <div class="project-basic-row project-basic-description-row"><span class="project-basic-label">项目简介</span><span class="project-basic-value project-basic-description">{{ form.description || '添加一段项目简介' }}</span><el-button text type="primary" @click="openBaseEditor('description')">编辑</el-button></div>
              <div class="project-basic-row"><span class="project-basic-label">项目 ID</span><span class="project-basic-value project-id-value">{{ project.id }}</span><span class="project-basic-readonly">固定</span></div>
              <div class="project-basic-row"><span class="project-basic-label">项目语言</span><span class="project-basic-value">简体中文</span><span class="project-basic-readonly">默认</span></div>
              <div class="project-basic-row"><span class="project-basic-label">代理前缀</span><span class="project-basic-value project-id-value">/{{ form.proxyPrefix || defaultProxyPrefix }}</span><el-button text type="primary" @click="openBaseEditor('prefix')">编辑</el-button></div>
            </div>
            <div class="project-basic-actions">
              <div><h3>项目操作</h3><p>将项目配置和业务编排保存为 JSON 文件。</p></div>
              <el-button @click="exportProjectJson"><Download :size="15" />项目导出</el-button>
            </div>
            <div class="project-proxy-section">
              <div class="project-basic-actions"><div><h3>代理 Swagger</h3><p>只读透传环境管理中的 Swagger 地址，统一通过本地代理前缀访问。</p></div></div>
              <div v-if="environments.length" class="project-proxy-list">
                <article v-for="environment in environments" :key="environment.localId" class="project-proxy-card">
                  <div class="project-proxy-card-head"><div><strong>{{ environment.name || '未命名环境' }}</strong><span>{{ environment.url }}</span></div><el-tag effect="plain">只读代理</el-tag></div>
                  <div class="project-proxy-route"><span>Swagger 2</span><code>{{ proxySwagger2Url(environment.id) }}</code><button type="button" @click="copyText(proxySwagger2Url(environment.id))">复制</button></div>
                  <div class="project-proxy-route"><span>OpenAPI 3</span><code>{{ proxySwagger3Url(environment.id) }}</code><button type="button" @click="copyText(proxySwagger3Url(environment.id))">复制</button></div>
                </article>
              </div>
              <el-empty v-else description="请先在环境管理中添加 Swagger 来源" :image-size="56" />
            </div>
          </div>
        </template>
        <template v-else-if="section === 'app'">
          <div class="settings-section-heading"><div><h2>应用设置</h2><p>管理本地服务的默认监听端口，端口变更将在重启桌面应用后生效。</p></div></div>
          <div class="application-settings-card">
            <div class="application-settings-row"><div><strong>默认监听端口</strong><span>外部代理、Swagger 地址和 API 转发统一使用此端口。</span></div><el-input-number v-model="runtimePortDraft" :min="1024" :max="65535" controls-position="right" /></div>
            <div class="application-settings-note">当前监听地址：127.0.0.1:{{ runtimePort }}。保存后请重启应用，新的代理端口才会开始监听。</div>
          </div>
        </template>
        <template v-else-if="section === 'environment'">
          <div class="settings-section-heading"><div><h2>环境管理 <span v-if="!environmentLoading" class="settings-section-count">{{ environments.length }} 个环境</span></h2><p>配置 Swagger 地址、环境类型、连接检测和缓存策略。</p></div><el-button type="primary" @click="addEnvironment"><Plus :size="15" />添加环境</el-button></div>
          <div v-loading="environmentLoading" class="settings-inline-list">
            <article v-for="(environment, index) in environments" :key="environment.localId" class="settings-inline-card">
              <div class="settings-inline-card-head"><el-input v-model="environment.name" :placeholder="`环境 ${index + 1}`" /><div class="settings-inline-card-actions"><el-switch v-model="environment.enabled" active-text="启用" /><el-button :icon="Minus" circle title="删除环境" aria-label="删除环境" @click="removeEnvironment(environment)" /></div></div>
              <div class="settings-inline-grid"><label><span>Swagger 地址</span><el-input v-model="environment.url" placeholder="http://host/v2/api-docs" /></label><label><span>Token Header</span><el-input v-model="environment.authHeader" placeholder="Authorization" /></label><label><span>环境类型</span><el-select v-model="environment.sourceType" @change="syncCachePolicy(environment)"><el-option label="服务器" value="STABLE" /><el-option label="研发本地" value="DEV" /></el-select></label><label><span>缓存策略</span><el-select v-model="environment.cachePolicy"><el-option label="严格实时" value="STRICT" :disabled="environment.sourceType === 'DEV'" /><el-option label="失败用缓存" value="FALLBACK" /><el-option label="失败跳过" value="OPTIONAL" /></el-select></label><label><span>来源权重</span><el-input-number v-model="environment.weight" :min="-999" :max="999" controls-position="right" /></label><label><span>认证器</span><el-select v-model="environment.authenticatorType"><el-option label="不启用" value="NONE" /><el-option label="两阶段 SSO" value="SSO_TWO_STEP" /></el-select></label></div>
              <div v-if="environment.authenticatorType === 'SSO_TWO_STEP'" class="settings-inline-subsection"><div class="settings-inline-subsection-head"><strong>两阶段 SSO</strong><span>用于测试连接和刷新鉴权 Token，保存后对当前环境生效。</span></div><div class="settings-inline-grid"><label><span>Session URL</span><el-input v-model="environment.ssoSessionUrl" placeholder="https://sso.example.com/session" /></label><label><span>Token URL</span><el-input v-model="environment.ssoTokenUrl" placeholder="https://sso.example.com/token" /></label><label><span>App ID</span><el-input v-model="environment.ssoAppId" placeholder="SSO 应用标识" /></label><label><span>测试账号</span><el-input v-model="environment.authenticatorAccount" placeholder="不保存，仅用于连接测试" /></label></div></div>
              <div class="settings-inline-card-foot"><el-tag v-if="environment.message" :type="environment.status === 'error' ? 'danger' : environment.status === 'ok' ? 'success' : 'warning'" effect="plain">{{ environment.message }}</el-tag><span></span><div class="settings-inline-card-foot-actions"><el-button :loading="environment.status === 'checking'" @click="checkEnvironment(environment)">测试连接</el-button><el-button type="primary" :loading="environment.status === 'saving'" @click="saveEnvironment(environment)">保存</el-button></div></div>
            </article>
            <el-alert v-if="environmentLoadError" :title="environmentLoadError" type="error" :closable="false" show-icon />
            <el-empty v-else-if="!environmentLoading && !environments.length" description="还没有配置环境" />
          </div>
        </template>
        <template v-else-if="section === 'headers'">
          <div class="settings-section-heading"><div><h2>请求过滤</h2><p>使用 header.version、body.data.test 这类路径定位工作区预览内容。</p></div></div>
          <RequestFilterTable v-model="requestFilterNames" />
        </template>
        <template v-else-if="section === 'auth'">
          <div class="settings-section-heading"><div><h2>鉴权配置</h2><p>管理当前环境的 Token 角色和默认身份，所有角色统一提交。</p></div><div class="settings-section-heading-actions"><el-button type="primary" @click="addToken('BOUND')"><Plus :size="15" />绑定模式</el-button><el-button type="primary" plain :disabled="activeEnvironment?.authenticatorType !== 'SSO_TWO_STEP'" @click="addToken('AUTHENTICATOR')"><RefreshCw :size="15" />认证器模式</el-button></div></div>
          <div class="settings-inline-list">
            <article v-for="profile in tokens" :key="profile.id" class="settings-inline-card">
              <div class="settings-inline-card-head"><el-input v-model="profile.name" placeholder="用户名称" /><div class="settings-inline-card-actions"><el-tag effect="plain">{{ profile.mode === 'AUTHENTICATOR' ? '认证器模式' : '绑定模式' }}</el-tag><el-button :icon="Minus" circle title="删除用户" aria-label="删除用户" @click="removeToken(profile)" /></div></div>
              <div class="settings-inline-grid"><label><span>Token Header</span><el-input v-model="profile.header" placeholder="Authorization" /></label><label><span>Token 值</span><el-input v-model="profile.token" type="password" show-password :disabled="profile.mode === 'AUTHENTICATOR'" placeholder="输入 Token" /></label><label v-if="profile.mode === 'AUTHENTICATOR'"><span>授权账号</span><el-input v-model="profile.account" placeholder="输入 SSO 授权账号" /></label><label v-if="profile.refreshedAt"><span>最近刷新</span><el-input :model-value="profile.refreshedAt" disabled /></label></div>
              <div v-if="profile.mode === 'AUTHENTICATOR'" class="settings-inline-card-foot"><span class="settings-muted">{{ profile.refreshedAt ? `最近刷新：${profile.refreshedAt}` : '认证器 Token 尚未刷新' }}</span><el-button :loading="profile.status === 'refreshing'" @click="refreshToken(profile)">刷新 Token</el-button></div>
            </article>
            <el-empty v-if="!tokens.length" description="还没有鉴权角色" />
          </div>
        </template>
        <template v-else></template>
        </div>
        <footer class="settings-action-bar">
          <span class="settings-action-hint">{{ sectionActionHint }}</span>
          <div class="settings-action-actions">
            <el-button v-if="section === 'base'" type="primary" :loading="saving" @click="saveBase">保存项目</el-button>
            <el-button v-else-if="section === 'app'" type="primary" @click="saveAppSettings">保存应用设置</el-button>
            <el-button v-else-if="section === 'headers'" type="primary" :loading="headerSaving" @click="saveHeaders">保存过滤</el-button>
            <el-button v-else-if="section === 'auth'" type="primary" :loading="authSaving" @click="saveTokens">保存鉴权</el-button>
            <el-button type="primary" plain @click="close">关闭设置</el-button>
          </div>
        </footer>
      </main>
    </div>
    <el-dialog v-model="baseEditorVisible" :title="baseEditorTitle" width="480px" append-to-body class="base-info-editor">
      <div v-if="baseEditorField === 'icon'" class="project-icon-options">
        <button v-for="option in projectIconOptions" :key="option.key" type="button" class="project-icon-option" :class="[`tone-${option.tone}`, { selected: form.icon === option.key }]" :aria-label="option.label" @click="form.icon = option.key">
          <component :is="option.icon" :size="21" /><span>{{ option.label }}</span>
        </button>
      </div>
      <el-input v-else-if="baseEditorField === 'name'" v-model="form.name" maxlength="80" show-word-limit placeholder="输入项目名称" />
      <el-input v-else-if="baseEditorField === 'description'" v-model="form.description" class="project-description-editor" type="textarea" :rows="5" maxlength="500" show-word-limit placeholder="简要说明项目用途、所属业务或接口范围" />
      <el-input v-if="baseEditorField === 'prefix'" v-model="form.proxyPrefix" maxlength="64" placeholder="例如 kt-agent" class="base-prefix-editor"><template #prefix>/</template></el-input>
      <template #footer><el-button @click="baseEditorVisible = false">取消</el-button><el-button type="primary" :loading="saving" @click="saveBase">保存</el-button></template>
    </el-dialog>
  </section>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue';
import { ElMessage } from 'element-plus';
import { Brackets, Cloud, Download, KeyRound, Layers3, Minus, Plus, RefreshCw, Server, Settings, SlidersHorizontal, Sparkles, Sun, UsersRound } from 'lucide-vue-next';
import { api, type Project, type SwaggerSource } from '../api/client';
import { createUuid } from '../utils/uuid';
import RequestFilterTable from './RequestFilterTable.vue';
import { normalizeRequestFilterPath, normalizeRequestFilters, parseRequestFilters, serializeRequestFilters, type RequestFilter } from '../utils/requestFilters';

type Section = 'base' | 'app' | 'environment' | 'headers' | 'auth' | 'swagger';
const props = defineProps<{ modelValue: boolean; project: Project | null; activeSourceId?: string; initialSection?: Section }>();
const emit = defineEmits<{ 'update:modelValue': [value: boolean]; saved: [project: Project]; close: [] }>();
const visible = ref(props.modelValue);
const section = ref<Section>(props.initialSection === 'swagger' ? 'base' : (props.initialSection || 'base'));
const saving = ref(false);
const environmentLoading = ref(false);
const environmentLoadError = ref('');
const headerSaving = ref(false);
const authSaving = ref(false);
const environments = ref<EnvironmentDraft[]>([]);
const headers = ref<RequestFilter[]>([]);
const requestFilterNames = ref<RequestFilter[]>([]);
interface TokenProfile { id: string; name: string; header: string; token: string; mode: 'BOUND' | 'AUTHENTICATOR'; account?: string; refreshedAt?: string; status?: 'refreshing' | 'error'; }
const tokens = ref<TokenProfile[]>([]);
const form = reactive({ name: '', description: '', icon: '', proxyPrefix: '' });
const runtimePort = ref(7363);
const runtimePortDraft = ref(7363);
interface EnvironmentDraft extends SwaggerSource { localId: string; authenticatorAccount?: string; status?: 'checking' | 'saving' | 'ok' | 'error'; message?: string; }
const activeEnvironment = computed(() => environments.value.find((item) => String(item.id) === String(props.activeSourceId)) || environments.value.find((item) => item.enabled) || environments.value[0]);
const baseEditorVisible = ref(false);
const baseEditorField = ref<'name' | 'description' | 'icon' | 'prefix'>('name');
const projectIconOptions = [
  { key: 'sparkles', label: '星光', icon: Sparkles, tone: 'purple' },
  { key: 'sun', label: '太阳', icon: Sun, tone: 'yellow' },
  { key: 'users', label: '团队', icon: UsersRound, tone: 'blue' },
  { key: 'cloud', label: '云端', icon: Cloud, tone: 'pink' },
  { key: 'layers', label: '服务', icon: Layers3, tone: 'green' }
];
const selectedIcon = computed(() => projectIconOptions.find((item) => item.key === (form.icon || '').split('|')[0]) || projectIconOptions[0]);
const baseEditorTitle = computed(() => ({ name: '编辑项目名称', description: '编辑项目简介', icon: '修改项目图标', prefix: '设置代理前缀' })[baseEditorField.value]);
const menu = [
  { key: 'base' as Section, label: '项目概览', icon: Settings },
  { key: 'app' as Section, label: '应用设置', icon: SlidersHorizontal },
  { key: 'environment' as Section, label: '环境管理', icon: Server },
  { key: 'headers' as Section, label: '请求过滤', icon: Brackets },
  { key: 'auth' as Section, label: '身份与鉴权', icon: KeyRound }
];
const sectionActionHint = computed(() => {
  if (section.value === 'app') return '应用设置保存后需要重启桌面应用，新的监听端口才会生效。';
  if (section.value === 'environment') return '环境配置按卡片独立保存，测试连接不会自动保存修改。';
  if (section.value === 'headers') return '请求过滤规则统一提交，保存后立即应用到工作台。';
  if (section.value === 'auth') return '鉴权角色统一保存到当前项目和环境。';
  if (section.value === 'swagger') return 'Swagger 数据为只读入口，无需单独保存。';
  return '项目名称、简介和图标可分别编辑。';
});

watch(() => props.modelValue, (value) => { visible.value = value; if (value) void load(); }, { immediate: true });
watch(visible, (value) => emit('update:modelValue', value));
watch(() => props.project, () => { if (visible.value) void load(); });
watch(() => props.activeSourceId, () => { if (visible.value) void loadTokens(); });
watch(() => props.initialSection, (value) => { if (value) section.value = value === 'swagger' ? 'base' : value; });

async function load() {
  if (!props.project) return;
  const currentProject = await api.getProject(props.project.id).catch(() => props.project as Project);
  form.name = currentProject.name;
  form.description = currentProject.description || '';
  form.icon = currentProject.icon || 'sparkles';
  form.proxyPrefix = currentProject.proxyPrefix || ('project-' + currentProject.id);
  try {
    const config = await api.getRuntimeConfig();
    runtimePort.value = config.listenPort;
    runtimePortDraft.value = config.listenPort;
  } catch { /* Keep the default for browser preview or an older service. */ }
  await loadEnvironments(currentProject.id);
  headers.value = parseRequestFilters(currentProject.headerFilters);
  requestFilterNames.value = headers.value.map((rule) => ({ ...rule }));
  await loadTokens();
}

async function loadEnvironments(projectId: number) {
  environmentLoading.value = true;
  environmentLoadError.value = '';
  try {
    environments.value = (await api.listSources(projectId)).map((item) => ({ ...item, localId: `saved-${item.id}` }));
  } catch (error) {
    environments.value = [];
    environmentLoadError.value = errorMessage(error, '环境配置读取失败，请重试');
  } finally { environmentLoading.value = false; }
}

async function loadTokens() {
  if (!props.project) return;
  try {
    const sourceKey = props.activeSourceId || 'default';
    const raw = localStorage.getItem(`swagger-translation:tokens:${props.project.id}:${sourceKey}`) || localStorage.getItem(`swagger-translation:tokens:${props.project.id}`) || '[]';
    const parsed = JSON.parse(raw);
    tokens.value = Array.isArray(parsed) ? parsed.map(normalizeToken) : [];
  } catch { tokens.value = []; }
}

function normalizeToken(value: unknown, index: number): TokenProfile {
  const item = value && typeof value === 'object' ? value as Partial<TokenProfile> : {};
  return { id: typeof item.id === 'string' && item.id ? item.id : `token-${index}`, name: item.name || `用户 ${index + 1}`, header: item.header || 'Authorization', token: item.token || '', mode: item.mode === 'AUTHENTICATOR' ? 'AUTHENTICATOR' : 'BOUND', account: item.account || '', refreshedAt: item.refreshedAt };
}

async function saveBase() {
  if (!props.project || !form.name.trim()) { ElMessage.warning('项目名称不能为空'); return; }
  saving.value = true;
  try {
    const project = await api.updateProject(props.project.id, { name: form.name, description: form.description, icon: form.icon, proxyPrefix: form.proxyPrefix.replace(/^\/+|\/+$/g, '') || ('project-' + props.project.id) });
    ElMessage.success('项目基础信息已保存');
    emit('saved', project);
    baseEditorVisible.value = false;
  } catch (error) {
    ElMessage.error(errorMessage(error, '项目基础信息保存失败'));
  } finally { saving.value = false; }
}

async function saveAppSettings() {
  if (runtimePortDraft.value === runtimePort.value) { ElMessage.info('监听端口没有变化'); return; }
  try {
    const config = await api.updateRuntimeConfig(runtimePortDraft.value);
    runtimePort.value = config.listenPort;
    ElMessage.success('应用端口已保存，重启桌面应用后生效');
  } catch (error) {
    ElMessage.error(errorMessage(error, '应用端口保存失败'));
  }
}

function openBaseEditor(field: typeof baseEditorField.value) { baseEditorField.value = field; baseEditorVisible.value = true; }

const defaultProxyPrefix = computed(() => 'project-' + (props.project?.id || 'current'));
function proxyBaseUrl() {
  const prefix = form.proxyPrefix || defaultProxyPrefix.value;
  return 'http://127.0.0.1:' + runtimePort.value + '/' + prefix;
}
function proxySwagger2Url(_sourceId: number) { return proxyBaseUrl() + '/swagger-source/v2'; }
function proxySwagger3Url(_sourceId: number) { return proxyBaseUrl() + '/swagger-source/v3'; }
async function copyText(value: string) {
  try { await navigator.clipboard.writeText(value); ElMessage.success('地址已复制'); } catch { ElMessage.warning('当前环境不支持复制'); }
}

async function exportProjectJson() {
  if (!props.project) return;
  const [sources, flows] = await Promise.all([api.listSources(props.project.id), api.listFlows(props.project.id)]);
  const payload = { format: 'swagger-local-workbench-project', version: 1, exportedAt: new Date().toISOString(), project: await api.getProject(props.project.id), sources, flows };
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = `${(form.name || 'project').replace(/[\\/:*?"<>|]+/g, '_')}.json`;
  anchor.click();
  URL.revokeObjectURL(url);
  ElMessage.success('项目 JSON 已导出');
}

async function saveHeaders() {
  if (!props.project) return;
  const invalidRule = requestFilterNames.value.find((rule) => !normalizeRequestFilterPath(rule.path));
  if (invalidRule) {
    ElMessage.warning('过滤路径必须包含范围和字段，例如 header.version 或 body.data.test');
    return;
  }
  const normalized = normalizeRequestFilters(requestFilterNames.value);
  if (normalized.length !== requestFilterNames.value.length) {
    ElMessage.warning('过滤路径不能重复，请检查后再保存');
    return;
  }
  headerSaving.value = true;
  try {
    await api.updateProject(props.project.id, { headerFilters: serializeRequestFilters(normalized) });
    const persistedProject = await api.getProject(props.project.id);
    headers.value = parseRequestFilters(persistedProject.headerFilters);
    requestFilterNames.value = headers.value.map((rule) => ({ ...rule }));
    emit('saved', persistedProject);
    window.dispatchEvent(new CustomEvent('workbench-request-filters-change', { detail: headers.value }));
    ElMessage.success('请求过滤已保存');
  } catch (error) {
    ElMessage.error(errorMessage(error, '请求过滤保存失败'));
  } finally { headerSaving.value = false; }
}
function addEnvironment() { environments.value.push({ localId: createUuid(), id: 0, projectId: props.project?.id || 0, name: '', url: '', authHeader: 'Authorization', enabled: true, weight: 0, sourceType: 'STABLE', cachePolicy: 'STRICT', authenticatorType: 'NONE', ssoSessionUrl: '', ssoTokenUrl: '', ssoAppId: '', authenticatorAccount: '' }); }
function syncCachePolicy(environment: EnvironmentDraft) { if (environment.sourceType === 'DEV' && environment.cachePolicy === 'STRICT') environment.cachePolicy = 'FALLBACK'; }
async function removeEnvironment(environment: EnvironmentDraft) { try { if (props.project && environment.id) await api.deleteSource(props.project.id, environment.id); environments.value = environments.value.filter((item) => item.localId !== environment.localId); window.dispatchEvent(new CustomEvent('workbench-sources-change')); } catch (error) { ElMessage.error(errorMessage(error, '环境删除失败')); } }
async function saveEnvironment(environment: EnvironmentDraft) { if (!props.project || !environment.name.trim() || !environment.url.trim()) { ElMessage.warning('请填写环境名称和 Swagger 地址'); return; } environment.status = 'saving'; try { const payload = { name: environment.name.trim(), url: environment.url.trim(), authHeader: environment.authHeader?.trim(), weight: environment.weight, sourceType: environment.sourceType, cachePolicy: environment.cachePolicy, enabled: environment.enabled, authenticatorType: environment.authenticatorType, ssoSessionUrl: environment.ssoSessionUrl?.trim(), ssoTokenUrl: environment.ssoTokenUrl?.trim(), ssoAppId: environment.ssoAppId?.trim(), ssoSessionAccountField: environment.ssoSessionAccountField, ssoSessionAppIdField: environment.ssoSessionAppIdField, ssoSessionCodeJsonPath: environment.ssoSessionCodeJsonPath, ssoTokenSessionCodeField: environment.ssoTokenSessionCodeField, ssoTokenAppIdField: environment.ssoTokenAppIdField, ssoTokenJsonPath: environment.ssoTokenJsonPath }; if (environment.id) { const saved = await api.updateSource(props.project.id, environment.id, payload); Object.assign(environment, saved); } else { const saved = await api.createSource(props.project.id, payload); Object.assign(environment, saved, { localId: `saved-${saved.id}` }); } environment.status = 'ok'; environment.message = '环境配置已保存'; window.dispatchEvent(new CustomEvent('workbench-sources-change')); } catch (error) { environment.status = 'error'; environment.message = error instanceof Error ? error.message : String(error); } }
async function checkEnvironment(environment: EnvironmentDraft) { if (!props.project || !environment.url.trim()) { ElMessage.warning('请先填写 Swagger 地址，再测试连接'); return; } environment.status = 'checking'; try { const result = await api.inspectSource(props.project.id, { name: environment.name.trim() || '临时环境', url: environment.url.trim(), authHeader: environment.authHeader || 'Authorization', weight: environment.weight, sourceType: environment.sourceType, cachePolicy: environment.cachePolicy, authenticatorType: environment.authenticatorType, ssoSessionUrl: environment.ssoSessionUrl, ssoTokenUrl: environment.ssoTokenUrl, ssoAppId: environment.ssoAppId, ssoSessionAccountField: environment.ssoSessionAccountField, ssoSessionAppIdField: environment.ssoSessionAppIdField, ssoSessionCodeJsonPath: environment.ssoSessionCodeJsonPath, ssoTokenSessionCodeField: environment.ssoTokenSessionCodeField, ssoTokenAppIdField: environment.ssoTokenAppIdField, ssoTokenJsonPath: environment.ssoTokenJsonPath }); environment.status = 'ok'; environment.message = `检测到 ${countOperations(result)} 个接口`; } catch (error) { environment.status = 'error'; environment.message = error instanceof Error ? error.message : String(error); } }
function addToken(mode: TokenProfile['mode']) { tokens.value.push({ id: createUuid(), name: tokens.value.length ? `用户 ${tokens.value.length + 1}` : '默认用户', header: 'Authorization', token: '', mode, account: '' }); }
function removeToken(profile: TokenProfile) { tokens.value = tokens.value.filter((item) => item.id !== profile.id); }
function setDefault(_profile: TokenProfile) { /* The workbench uses the selected token id, not a second default flag. */ }
function tokenKey() { return props.project ? `swagger-translation:tokens:${props.project.id}:${props.activeSourceId || 'default'}` : ''; }
async function saveTokens() { if (!props.project) return; authSaving.value = true; try { localStorage.setItem(tokenKey(), JSON.stringify(tokens.value)); ElMessage.success('身份与鉴权已保存'); } finally { authSaving.value = false; } }
async function refreshToken(profile: TokenProfile) {
  if (!props.project || profile.mode !== 'AUTHENTICATOR') return;
  if (!profile.account?.trim()) { ElMessage.warning('请先填写授权账号'); return; }
  profile.status = 'refreshing';
  try {
    const result = await api.resolveAuthenticatorToken(props.project.id, {
      account: profile.account.trim(),
      tokenHeader: profile.header || 'Authorization',
      sourceId: Number(activeEnvironment.value?.id || props.activeSourceId || 0) || undefined
    });
    profile.token = result.token;
    profile.header = result.tokenHeader || profile.header;
    profile.refreshedAt = result.refreshedAt;
    profile.status = undefined;
    ElMessage.success(`Token 已刷新：${profile.name || '未命名用户'}`);
  } catch (error) {
    profile.status = 'error';
    ElMessage.error(errorMessage(error, 'Token 刷新失败'));
  }
}
function countOperations(value: Record<string, unknown>) { const paths = value.paths && typeof value.paths === 'object' ? value.paths as Record<string, unknown> : {}; return Object.values(paths).reduce<number>((total, item) => total + (item && typeof item === 'object' ? Object.keys(item).filter((key) => ['get', 'post', 'put', 'delete', 'patch', 'head', 'options', 'trace'].includes(key)).length : 0), 0); }
function openSwaggerJson() { window.dispatchEvent(new CustomEvent('workbench-window-action', { detail: 'swagger-json-view' })); }
function errorMessage(error: unknown, fallback: string) { return error instanceof Error && error.message ? error.message : fallback; }

function close() {
  visible.value = false;
  emit('close');
}
</script>

<style scoped>
.settings-workspace { display: block; height: 100%; min-height: 0; overflow: hidden; background: #fff; }
.settings-workspace-body { display: grid; grid-template-columns: 176px minmax(0, 1fr); height: 100%; min-height: 0; }
.settings-workspace-nav { display: grid; align-content: start; gap: 3px; padding: 12px 8px; border-right: 1px solid var(--border-default); background: #f7f8fa; }
.settings-workspace-nav button { display: flex; align-items: center; gap: 9px; height: var(--control-height); border: 0; border-radius: 6px; background: transparent; padding: 0 12px; color: #526175; font: inherit; text-align: left; cursor: pointer; }
.settings-workspace-nav button:hover { background: #e7ebf2; }
.settings-workspace-nav button.active { background: var(--primary); color: #fff; }
.settings-workspace-content { display: grid; grid-template-rows: minmax(0, 1fr) auto; min-width: 0; min-height: 0; height: 100%; overflow: hidden; background: #fff; }
.settings-section-scroll { min-width: 0; min-height: 0; overflow: auto; overscroll-behavior: contain; padding: 20px 24px; }
.settings-section-heading { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; margin-bottom: 18px; }
.settings-section-heading-actions { display: flex; flex: 0 0 auto; align-items: center; gap: 8px; }
.settings-section-heading h2 { margin: 0; color: var(--text-primary); font-size: 16px; line-height: 1.4; }
.settings-section-heading p { margin: 4px 0 0; color: var(--text-muted); font-size: 12px; line-height: 1.5; }
.settings-form { max-width: 700px; }
.settings-action-bar { position: sticky; bottom: 0; z-index: 2; display: flex; min-height: 58px; align-items: center; justify-content: space-between; gap: 16px; border-top: 1px solid var(--border-default); background: rgb(251 252 254 / 96%); padding: 10px 24px; box-shadow: 0 -4px 12px rgb(31 41 55 / 4%); backdrop-filter: blur(8px); }
.settings-action-hint { min-width: 0; color: var(--text-muted); font-size: 12px; line-height: 1.4; }
.settings-action-actions { display: flex; flex: 0 0 auto; align-items: center; gap: 8px; }
.settings-inline-list { display: grid; gap: 12px; max-width: 980px; }
.settings-inline-card { display: grid; gap: 12px; padding: 14px; border: 1px solid var(--border-default); border-radius: 8px; background: #fff; }
.settings-inline-card-head, .settings-inline-card-foot { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.settings-inline-card-actions { display: flex; align-items: center; gap: 8px; }
.settings-inline-card-foot-actions { display: flex; align-items: center; gap: 8px; }
.settings-inline-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.settings-inline-grid label { display: grid; gap: 5px; color: var(--text-secondary); font-size: 12px; }
.settings-inline-subsection { display: grid; gap: 12px; padding: 12px; border: 1px solid var(--border-subtle); border-radius: 7px; background: var(--bg-subtle); }
.settings-inline-subsection-head { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; color: var(--text-secondary); font-size: 12px; }
.settings-inline-subsection-head span { color: var(--text-muted); font-size: 11px; }
.settings-inline-card-foot > :first-child { margin-right: auto; }
.settings-header-select { width: min(100%, 720px); }
.settings-summary-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 12px; }
.settings-summary-card { display: grid; gap: 6px; padding: 15px; border: 1px solid #dfe4eb; border-radius: 8px; background: #fbfcfe; }
.settings-summary-card strong { color: #25324a; }
.settings-summary-card span, .settings-summary-card small { overflow: hidden; color: #718096; text-overflow: ellipsis; white-space: nowrap; }
.settings-chip-list { display: flex; flex-wrap: wrap; gap: 8px; }
.settings-muted, .settings-json-note { color: #8b96a6; font-size: 13px; }
.settings-json-note { padding: 18px; border: 1px dashed #cbd5e1; border-radius: 8px; background: #f8fafc; }
@media (max-width: 700px) { .settings-workspace-body { grid-template-columns: 140px minmax(0, 1fr); } .settings-section-scroll { padding: 18px; } .settings-action-bar { align-items: flex-start; flex-direction: column; padding: 10px 18px; } .settings-action-actions { width: 100%; justify-content: flex-end; } .settings-section-heading-actions { align-items: stretch; flex-direction: column; } .settings-inline-grid { grid-template-columns: 1fr; } .settings-inline-card-head, .settings-inline-card-foot { align-items: flex-start; flex-direction: column; } }
</style>
