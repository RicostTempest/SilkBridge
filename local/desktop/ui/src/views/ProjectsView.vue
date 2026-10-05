<template>
  <div class="projects-workspace" :class="{ 'is-embedded': embedded }">
    <header class="projects-toolbar">
      <div class="projects-toolbar-title">
        <h1>项目管理</h1>
        <span class="projects-count">{{ projects.length }} 个项目</span>
      </div>
      <div class="projects-toolbar-actions">
        <el-button class="toolbar-quiet-button" :icon="RefreshCw" title="刷新项目" aria-label="刷新项目" @click="loadProjects" />
        <el-button class="toolbar-quiet-button" :icon="Upload" @click="importProjectJson">导入项目</el-button>
        <el-button type="primary" @click="openCreate"><Plus :size="16" />新建项目</el-button>
      </div>
    </header>

    <div v-loading="loading" class="project-grid">
      <article v-for="project in projects" :key="project.id" class="project-card" @dblclick="openProject(project)">
        <div class="project-card-head">
          <button type="button" class="project-icon" :class="`tone-${projectIcon(project).tone}`" :title="`打开 ${project.name}`" @click="openProject(project)">
            <component :is="projectIcon(project).icon" :size="23" />
          </button>
          <div class="project-card-actions" aria-label="项目操作">
            <el-tooltip content="导出项目 JSON" placement="top" effect="light" :show-after="0">
              <button type="button" class="project-card-action" aria-label="导出项目 JSON" @click.stop="exportProjectJson(project)"><Download :size="16" /></button>
            </el-tooltip>
            <el-tooltip content="独立窗口打开" placement="top" effect="light" :show-after="0">
              <button type="button" class="project-card-action" aria-label="独立窗口打开" @click.stop="openProject(project)"><ExternalLink :size="16" /></button>
            </el-tooltip>
            <el-tooltip content="修改名称" placement="top" effect="light" :show-after="0">
              <button type="button" class="project-card-action" aria-label="修改名称" @click.stop="openConfig(project)"><Pencil :size="16" /></button>
            </el-tooltip>
            <el-tooltip content="删除项目" placement="top" effect="light" :show-after="0">
              <button type="button" class="project-card-action project-card-action-danger" aria-label="删除项目" @click.stop="removeProject(project)"><Trash2 :size="16" /></button>
            </el-tooltip>
          </div>
        </div>
        <button type="button" class="project-card-main" @click="openProject(project)">
          <h2 :title="project.name">{{ project.name }}</h2>
          <p>{{ project.description || '暂无项目简介' }}</p>
        </button>
        <div class="project-card-foot">
          <div class="project-card-foot-row project-route-row">
            <span class="project-card-foot-label">代理路由</span>
            <span class="project-route-value">/{{ project.proxyPrefix || ('project-' + project.id) }}</span>
          </div>
          <div class="project-card-foot-row project-environment-row">
            <span class="project-card-foot-label">可用环境</span>
            <div class="project-environment-list">
              <el-tooltip
                v-for="environment in visibleEnvironments(project)"
                :key="environment.id"
                :content="environmentTooltip(environment)"
                placement="top"
                effect="light"
                :show-after="0"
              >
                <span class="project-environment-chip">{{ environment.name || '未命名环境' }} {{ environment.weight ?? 0 }}</span>
              </el-tooltip>
              <el-tooltip
                v-if="hiddenEnvironmentCount(project) > 0"
                :content="hiddenEnvironmentTooltip(project)"
                placement="top"
                effect="light"
                :show-after="0"
              >
                <span class="project-environment-overflow">+{{ hiddenEnvironmentCount(project) }}</span>
              </el-tooltip>
              <span v-if="!availableEnvironments(project).length" class="project-environment-empty">暂无可用环境</span>
            </div>
          </div>
        </div>
      </article>
      <div v-if="!loading && !projects.length" class="projects-empty">
        <FolderOpen :size="30" />
        <strong>还没有项目</strong>
        <span>创建一个项目，开始管理 Swagger API。</span>
        <el-button type="primary" @click="openCreate"><Plus :size="15" />新建项目</el-button>
      </div>
    </div>

    <el-dialog
      v-model="dialogVisible"
      :title="editing ? `配置项目：${editing.name}` : '新建项目'"
      width="920px"
      class="project-config-dialog"
    >
      <el-tabs v-model="activeConfigTab">
        <el-tab-pane label="基础信息" name="base">
          <el-form label-position="top">
            <el-form-item label="项目名称">
              <el-input v-model="form.name" placeholder="例如：病历质控" />
            </el-form-item>
            <el-form-item label="项目说明">
              <el-input v-model="form.description" type="textarea" :rows="3" placeholder="接口归属、用途或迁移说明" />
            </el-form-item>
          </el-form>
        </el-tab-pane>

        <el-tab-pane v-if="false" label="环境管理" name="sources" :disabled="!editing">
          <div class="config-toolbar">
            <div>
                <strong>绑定运行环境</strong>
              <p class="muted compact-text">用加号添加多个来源，检测成功后可进入 API 工作台查看。</p>
            </div>
            <div class="toolbar">
              <el-button :icon="RefreshCw" title="刷新 Swagger 来源" aria-label="刷新 Swagger 来源" :loading="sourcesLoading" @click="loadSources" />
              <el-button type="primary" @click="addDraftSource">
                <Plus :size="16" />
                添加地址
              </el-button>
            </div>
          </div>
          <div class="source-editor-list">
            <div v-for="source in sourceDrafts" :key="source.localId" class="source-editor-row">
              <div class="source-editor-grid">
                <el-input v-model="source.name" placeholder="来源名称" />
                <el-input v-model="source.url" placeholder="Swagger URL，例如 http://host/v2/api-docs" />
                <el-input v-model="source.authHeader" placeholder="认证 Header" />
                <el-select v-model="source.sourceType" placeholder="环境类型" @change="syncSourceCachePolicy(source)">
                  <el-option label="服务器" value="STABLE" />
                  <el-option label="研发本地" value="DEV" />
                </el-select>
                <el-select v-model="source.cachePolicy" placeholder="缓存策略">
                  <el-option label="严格实时" value="STRICT" :disabled="source.sourceType === 'DEV'" />
                  <el-option label="失败用缓存" value="FALLBACK" />
                  <el-option label="失败跳过" value="OPTIONAL" />
                </el-select>
                <el-input-number v-model="source.weight" :min="-999" :max="999" controls-position="right" placeholder="权重" />
                <el-switch v-model="source.enabled" active-text="启用" />
              </div>
              <div class="source-editor-actions">
                <el-tag v-if="source.status === 'ok'" type="success" effect="plain">{{ source.message }}</el-tag>
                <el-tag v-else-if="source.status === 'warning'" type="warning" effect="plain">{{ source.message }}</el-tag>
                <el-tag v-else-if="source.status === 'error'" type="danger" effect="plain">{{ source.message }}</el-tag>
                <el-tag v-else-if="source.status === 'checking'" type="warning" effect="plain">检测中</el-tag>
                <el-button :loading="source.status === 'checking'" @click="checkDraftSource(source)">测试连接</el-button>
                <el-button :icon="Minus" title="移除 Swagger 来源" aria-label="移除 Swagger 来源" circle @click="removeDraftSource(source)" />
              </div>
            </div>
            <el-empty v-if="!sourceDrafts.length" description="还没有绑定 Swagger 地址" />
          </div>
        </el-tab-pane>

        <el-tab-pane v-if="false" label="鉴权配置" name="tokens" :disabled="!editing">
          <div class="config-toolbar">
            <div>
              <strong>访问角色</strong>
              <p class="muted compact-text">Token 按项目保存在当前浏览器，用于 API 工作台快速切换角色。</p>
            </div>
            <el-button type="primary" @click="addTokenProfile">
              <Plus :size="16" />
              添加角色
            </el-button>
          </div>
          <div class="token-editor-list">
            <div v-for="profile in tokenProfiles" :key="profile.id" class="token-editor-row">
              <el-input
                v-model="profile.name"
                autocomplete="off"
                :name="`project-token-name-${profile.id}`"
                placeholder="角色名，例如管理员"
              />
              <el-input
                v-model="profile.header"
                autocomplete="off"
                :name="`project-token-header-${profile.id}`"
                placeholder="Token Header，例如 Authorization 或 Ktoken"
              />
              <el-input
                v-model="profile.token"
                type="text"
                autocomplete="off"
                :name="`project-token-value-${profile.id}`"
                :input-style="tokenInputStyle(profile.id)"
                placeholder="Token 值"
              >
                <template #suffix>
                  <button
                    type="button"
                    class="token-visibility-toggle"
                    :aria-label="isTokenVisible(profile.id) ? '隐藏 Token' : '显示 Token'"
                    @click="toggleTokenVisibility(profile.id)"
                  >
                    <component :is="isTokenVisible(profile.id) ? EyeOff : Eye" :size="16" />
                  </button>
                </template>
              </el-input>
              <el-switch v-model="profile.isDefault" active-text="默认" @change="setDefaultToken(profile)" />
              <el-button :icon="Minus" title="移除 Token 角色" aria-label="移除 Token 角色" circle @click="removeTokenProfile(profile)" />
            </div>
            <el-empty v-if="!tokenProfiles.length" description="还没有 Token 角色" />
          </div>
        </el-tab-pane>
      </el-tabs>

      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="saveConfig">保存配置</el-button>
      </template>
    </el-dialog>

    <ProjectFeatureDialogs
      v-if="featureProject"
      :project="featureProject"
      v-model:environment="environmentDialogVisible"
      v-model:headers="headerDialogVisible"
      v-model:auth="authDialogVisible"
    />
  </div>
  <input ref="importInput" class="project-import-input" type="file" accept="application/json,.json" @change="handleImportFile" />
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { ElMessage, ElMessageBox } from 'element-plus';
import { Cloud, Download, ExternalLink, Eye, EyeOff, FolderOpen, Layers3, Pencil, Plus, RefreshCw, Sparkles, Sun, Trash2, Upload, UsersRound, Minus } from 'lucide-vue-next';
import { api, type Project, type SwaggerSource } from '../api/client';
import { readJsonStorage, removeStorage, writeJsonStorage } from '../utils/browserCache';
import { formatDateTime } from '../utils/dateTime';
import { createUuid } from '../utils/uuid';
import { openProjectWindow } from '../utils/projectWindows';
import ProjectFeatureDialogs from '../components/ProjectFeatureDialogs.vue';

const props = defineProps<{ embedded?: boolean }>();
const emit = defineEmits<{ 'open-project': [project: Project] }>();

const projectIconOptions = [
  { key: 'sparkles', icon: Sparkles, tone: 'purple' },
  { key: 'sun', icon: Sun, tone: 'yellow' },
  { key: 'users', icon: UsersRound, tone: 'blue' },
  { key: 'cloud', icon: Cloud, tone: 'pink' },
  { key: 'layers', icon: Layers3, tone: 'green' }
] as const;

interface SourceDraft {
  localId: string;
  id?: number;
  name: string;
  url: string;
  authHeader: string;
  sourceType: 'STABLE' | 'DEV';
  cachePolicy: 'STRICT' | 'FALLBACK' | 'OPTIONAL';
  enabled: boolean;
  weight: number;
  status?: 'checking' | 'ok' | 'warning' | 'error';
  message?: string;
}

interface TokenProfile {
  id: string;
  name: string;
  header: string;
  token: string;
  isDefault: boolean;
}

interface ProjectConfigCache {
  version: number;
  dialogVisible: boolean;
  activeConfigTab: string;
  editingProjectId: number | null;
  form: {
    name: string;
    description: string;
    basePath?: string;
    icon?: string;
  };
  sourceDrafts: SourceDraft[];
  tokenProfiles: TokenProfile[];
}

const router = useRouter();
const route = useRoute();
const projectConfigCacheKey = 'swagger-translation:project-config-draft';
const loading = ref(false);
const saving = ref(false);
const sourcesLoading = ref(false);
const dialogVisible = ref(false);
const activeConfigTab = ref('base');
const editing = ref<Project | null>(null);
const projects = ref<Project[]>([]);
const projectEnvironments = ref<Record<number, SwaggerSource[]>>({});
const featureProject = ref<Project | null>(null);
const environmentDialogVisible = ref(false);
const headerDialogVisible = ref(false);
const authDialogVisible = ref(false);
const sourceDrafts = ref<SourceDraft[]>([]);
const tokenProfiles = ref<TokenProfile[]>([]);
const visibleTokenIds = ref<Record<string, boolean>>({});
const form = reactive({
  name: '',
  description: '',
  basePath: '',
  icon: 'sparkles'
});
const importInput = ref<HTMLInputElement | null>(null);

function projectIcon(project: Project) {
  return projectIconOptions.find((item) => item.key === (project.icon || '').split('|')[0]) || projectIconOptions[0];
}

function openProjectManagementImport() { importInput.value?.click(); }
const importProjectJson = openProjectManagementImport;

function resetForm(project?: Project) {
  form.name = project?.name ?? '';
  form.description = project?.description ?? '';
  form.basePath = project?.basePath ?? '';
  form.icon = project?.icon || 'sparkles';
}

function openCreate() {
  editing.value = null;
  sourceDrafts.value = [];
  tokenProfiles.value = [];
  activeConfigTab.value = 'base';
  resetForm();
  dialogVisible.value = true;
}

async function openConfig(project: Project) {
  editing.value = project;
  activeConfigTab.value = 'base';
  resetForm(project);
  dialogVisible.value = true;
  await loadSources();
  loadTokenProfiles(project.id);
}

async function loadProjects() {
  loading.value = true;
  try {
    projects.value = await api.listProjects();
    const entries = await Promise.all(projects.value.map(async (project) => {
      try { return [project.id, await api.listSources(project.id)] as const; }
      catch { return [project.id, []] as const; }
    }));
    projectEnvironments.value = Object.fromEntries(entries);
  } finally {
    loading.value = false;
  }
}

function availableEnvironments(project: Project) {
  return (projectEnvironments.value[project.id] || []).slice()
    .filter((source) => source.enabled)
    .sort((left, right) => (right.weight || 0) - (left.weight || 0) || left.id - right.id);
}

function visibleEnvironments(project: Project) {
  // Keep the card compact while reserving the last chip for an explicit overflow indicator.
  const environments = availableEnvironments(project);
  return environments.length > 6 ? environments.slice(0, 5) : environments;
}

function hiddenEnvironmentCount(project: Project) {
  return Math.max(0, availableEnvironments(project).length - visibleEnvironments(project).length);
}

function hiddenEnvironmentTooltip(project: Project) {
  return availableEnvironments(project)
    .slice(visibleEnvironments(project).length)
    .map((environment) => `${environment.name || '未命名环境'} ${environment.weight ?? 0}`)
    .join('\n');
}

function environmentTooltip(environment: SwaggerSource) {
  const status = environment.lastHeartbeatStatus === 'SUCCESS' ? '在线' : environment.lastHeartbeatStatus === 'FAILED' ? '异常' : '未检测';
  return `${environment.name || '未命名环境'} · 权重 ${environment.weight ?? 0} · ${status}${environment.url ? `\n${environment.url}` : ''}`;
}

async function loadSources() {
  if (!editing.value) {
    return;
  }
  sourcesLoading.value = true;
  try {
    const sources = await api.listSources(editing.value.id);
    sourceDrafts.value = sources.map(toSourceDraft);
  } finally {
    sourcesLoading.value = false;
  }
}

async function saveConfig() {
  if (!form.name.trim()) {
    ElMessage.warning('请填写项目名称');
    activeConfigTab.value = 'base';
    return;
  }

  saving.value = true;
  try {
    let project = editing.value;
    const creating = !project;
    if (project) {
      project = await api.updateProject(project.id, form);
    } else {
      project = await api.createProject(form);
      editing.value = project;
    }

    if (!project) throw new Error('项目保存失败');

    await saveSourceDrafts(project.id);
    saveTokenProfiles(project.id);
    ElMessage.success('项目配置已保存');
    dialogVisible.value = false;
    clearProjectConfigCache();
    await loadProjects();
    if (creating) {
      if (!(await openProjectWindow(project.id, `API 工作台 · ${project.name}`))) {
        await router.push(`/projects/${project.id}`);
      } else {
        await router.replace('/projects');
      }
    }
  } finally {
    saving.value = false;
  }
}

function openEnvironmentManagement(project: Project) {
  featureProject.value = project;
  environmentDialogVisible.value = true;
}

function openHeaderFilters(project: Project) {
  featureProject.value = project;
  headerDialogVisible.value = true;
}

function openAuthConfig(project: Project) {
  featureProject.value = project;
  authDialogVisible.value = true;
}

async function openProject(project: Project) {
  if (props.embedded) {
    emit('open-project', project);
    return;
  }
  if (!(await openProjectWindow(project.id, `API 工作台 · ${project.name}`))) {
    await router.push(`/projects/${project.id}`);
  }
}

async function exportProjectJson(project: Project) {
  const [sources, flows] = await Promise.all([api.listSources(project.id), api.listFlows(project.id)]);
  const payload = { format: 'swagger-local-workbench-project', version: 1, exportedAt: new Date().toISOString(), project, sources, flows };
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = `${(project.name || 'project').replace(/[\\/:*?"<>|]+/g, '_')}.json`;
  anchor.click();
  URL.revokeObjectURL(url);
  ElMessage.success('项目 JSON 已导出');
}

async function handleImportFile(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0];
  if (!file) return;
  try {
    const parsed = JSON.parse(await file.text()) as { project?: Partial<Project> };
    if (!parsed.project?.name) throw new Error('文件中没有有效的项目数据');
    const created = await api.createProject({ name: `${parsed.project.name}（导入）`, icon: parsed.project.icon, description: parsed.project.description });
    ElMessage.success(`已导入项目：${created.name}`);
    await loadProjects();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : '项目导入失败');
  } finally {
    (event.target as HTMLInputElement).value = '';
  }
}

async function saveSourceDrafts(projectId: number) {
  const existing = await api.listSources(projectId);
  const keepIds = new Set(sourceDrafts.value.map((item) => item.id).filter(Boolean));
  for (const source of existing) {
    if (!keepIds.has(source.id)) {
      await api.deleteSource(projectId, source.id);
    }
  }

  for (const draft of sourceDrafts.value) {
    if (!draft.name.trim() || !draft.url.trim()) {
      continue;
    }
    const payload = {
      name: draft.name,
      url: draft.url,
      authHeader: draft.authHeader,
      enabled: draft.enabled,
      weight: draft.weight,
      sourceType: draft.sourceType,
      cachePolicy: draft.cachePolicy
    };
    if (draft.id) {
      await api.updateSource(projectId, draft.id, payload);
    } else {
      await api.createSource(projectId, payload);
    }
  }
}

async function removeProject(project: Project) {
  await ElMessageBox.confirm(`确定删除项目「${project.name}」？`, '删除项目', { type: 'warning' });
  await api.deleteProject(project.id);
  ElMessage.success('项目已删除');
  await loadProjects();
}

function addDraftSource() {
  sourceDrafts.value.push({
    localId: createUuid(),
    name: '',
    url: '',
    authHeader: '',
    sourceType: 'STABLE',
    cachePolicy: 'STRICT',
    weight: 0,
    enabled: true
  });
}

function syncSourceCachePolicy(source: SourceDraft) {
  if (source.sourceType === 'DEV' && source.cachePolicy === 'STRICT') {
    source.cachePolicy = 'FALLBACK';
  }
}

function removeDraftSource(source: SourceDraft) {
  sourceDrafts.value = sourceDrafts.value.filter((item) => item.localId !== source.localId);
}

async function checkDraftSource(source: SourceDraft) {
  if (!editing.value || !source.url.trim()) {
    ElMessage.warning('请先填写 Swagger URL');
    return;
  }
  source.status = 'checking';
  source.message = '检测中';
  try {
    if (source.id) {
      const data = await api.previewSource(editing.value.id, source.id, { tokenHeader: source.authHeader || 'Authorization' });
      source.status = 'ok';
      source.message = `${countOperations(data)} 个接口`;
    } else {
      source.status = 'ok';
      source.message = '保存后可检测接口数量';
    }
  } catch (error) {
    source.status = 'error';
    source.message = errorMessage(error);
  }
}

function addTokenProfile() {
  tokenProfiles.value.push({
    id: createUuid(),
    name: tokenProfiles.value.length ? `角色 ${tokenProfiles.value.length + 1}` : '默认角色',
    header: defaultTokenHeader(),
    token: '',
    isDefault: tokenProfiles.value.length === 0
  });
}

function removeTokenProfile(profile: TokenProfile) {
  tokenProfiles.value = tokenProfiles.value.filter((item) => item.id !== profile.id);
  if (profile.isDefault && tokenProfiles.value.length) {
    tokenProfiles.value[0].isDefault = true;
  }
}

function setDefaultToken(profile: TokenProfile) {
  if (!profile.isDefault) {
    if (!tokenProfiles.value.some((item) => item.isDefault)) {
      profile.isDefault = true;
    }
    return;
  }
  tokenProfiles.value.forEach((item) => {
    item.isDefault = item.id === profile.id;
  });
}

function loadTokenProfiles(projectId: number) {
  tokenProfiles.value = readTokenProfiles(projectId);
}

function saveTokenProfiles(projectId: number) {
  localStorage.setItem(tokenStorageKey(projectId), JSON.stringify(tokenProfiles.value));
}

function isTokenVisible(tokenId: string) {
  return visibleTokenIds.value[tokenId] === true;
}

function toggleTokenVisibility(tokenId: string) {
  visibleTokenIds.value = {
    ...visibleTokenIds.value,
    [tokenId]: !isTokenVisible(tokenId)
  };
}

function tokenInputStyle(tokenId: string) {
  return {
    WebkitTextSecurity: isTokenVisible(tokenId) ? 'none' : 'disc',
    fontFamily: 'ui-monospace, SFMono-Regular, SFMono-Regular, Consolas, Liberation Mono, Menlo, monospace'
  };
}

function readTokenProfiles(projectId: number): TokenProfile[] {
  const raw = localStorage.getItem(tokenStorageKey(projectId));
  if (!raw) {
    return [defaultTokenProfile()];
  }
  try {
    const parsed = JSON.parse(raw) as TokenProfile[];
    return parsed.length ? parsed : [];
  } catch {
    return [];
  }
}

function defaultTokenProfile(): TokenProfile {
  return {
    id: createUuid(),
    name: '默认角色',
    header: defaultTokenHeader(),
    token: '',
    isDefault: true
  };
}

function defaultTokenHeader() {
  return sourceDrafts.value.find((source) => source.authHeader.trim())?.authHeader.trim() || 'Authorization';
}

function tokenStorageKey(projectId: number) {
  return `swagger-translation:tokens:${projectId}`;
}

function persistProjectConfigCache() {
  if (!dialogVisible.value) {
    clearProjectConfigCache();
    return;
  }
  writeJsonStorage(projectConfigCacheKey, {
    version: 1,
    dialogVisible: true,
    activeConfigTab: activeConfigTab.value,
    editingProjectId: editing.value?.id ?? null,
    form: { name: form.name, description: form.description, basePath: form.basePath, icon: form.icon },
    sourceDrafts: sourceDrafts.value,
    tokenProfiles: tokenProfiles.value
  } satisfies ProjectConfigCache);
}

function restoreProjectConfigCache() {
  const cache = readJsonStorage<ProjectConfigCache | null>(projectConfigCacheKey, null);
  if (!cache || cache.version !== 1 || !cache.dialogVisible) {
    return false;
  }
  editing.value = cache.editingProjectId
    ? projects.value.find((project) => project.id === cache.editingProjectId) ?? null
    : null;
  activeConfigTab.value = 'base';
  form.name = cache.form?.name ?? '';
  form.description = cache.form?.description ?? '';
  form.basePath = cache.form?.basePath ?? '';
  form.icon = cache.form?.icon ?? 'sparkles';
  sourceDrafts.value = Array.isArray(cache.sourceDrafts) ? cache.sourceDrafts.map((draft, index) => ({
    localId: draft.localId || `restored-source-${index}`,
    id: draft.id,
    name: draft.name ?? '',
    url: draft.url ?? '',
    authHeader: draft.authHeader ?? '',
    sourceType: draft.sourceType === 'DEV' ? 'DEV' : 'STABLE',
    cachePolicy: normalizeCachePolicy(draft.cachePolicy, draft.sourceType),
    enabled: draft.enabled !== false,
    weight: Number.isFinite(draft.weight) ? draft.weight : 0,
    status: draft.status,
    message: draft.message
  })) : [];
  tokenProfiles.value = Array.isArray(cache.tokenProfiles) ? cache.tokenProfiles.map((profile, index) => ({
    id: profile.id || `restored-token-${index}`,
    name: profile.name ?? '',
    header: profile.header ?? defaultTokenHeader(),
    token: profile.token ?? '',
    isDefault: profile.isDefault === true
  })) : [];
  if (tokenProfiles.value.length && !tokenProfiles.value.some((profile) => profile.isDefault)) {
    tokenProfiles.value[0].isDefault = true;
  }
  dialogVisible.value = true;
  return true;
}

function clearProjectConfigCache() {
  removeStorage(projectConfigCacheKey);
}

function toSourceDraft(source: SwaggerSource): SourceDraft {
  return {
    localId: `saved-${source.id}`,
    id: source.id,
    name: source.name,
    url: source.url,
    authHeader: source.authHeader ?? '',
    sourceType: source.sourceType === 'DEV' ? 'DEV' : 'STABLE',
    cachePolicy: normalizeCachePolicy(source.cachePolicy, source.sourceType),
    weight: source.weight ?? 0,
    enabled: source.enabled,
    status: sourceStatus(source),
    message: sourceStatusMessage(source)
  };
}

function normalizeCachePolicy(policy?: string, sourceType?: string): 'STRICT' | 'FALLBACK' | 'OPTIONAL' {
  if (policy === 'FALLBACK' || policy === 'OPTIONAL' || policy === 'STRICT') {
    return policy;
  }
  return sourceType === 'DEV' ? 'FALLBACK' : 'STRICT';
}

function sourceStatus(source: SwaggerSource): SourceDraft['status'] {
  if (source.lastFetchStatus === 'FAILED' && source.cachedAt) {
    return 'warning';
  }
  if (source.lastFetchStatus === 'FAILED') {
    return 'error';
  }
  return source.lastFetchedAt || source.cachedAt ? 'ok' : undefined;
}

function sourceStatusMessage(source: SwaggerSource) {
  if (source.lastFetchStatus === 'FAILED' && source.cachedAt) {
    return `使用缓存 ${formatDateTime(source.cachedAt)}`;
  }
  if (source.lastFetchStatus === 'FAILED') {
    return source.lastFetchError || '最近拉取失败';
  }
  if (source.cachedAt) {
    return `已缓存 ${formatDateTime(source.cachedAt)}`;
  }
  return source.lastFetchedAt ? `已检测 ${formatDateTime(source.lastFetchedAt)}` : undefined;
}

function countOperations(openapi: Record<string, unknown>) {
  const paths = asRecord(openapi.paths);
  if (!paths) {
    return 0;
  }
  const methods = new Set(['get', 'post', 'put', 'delete', 'patch', 'head', 'options', 'trace']);
  return Object.values(paths).reduce<number>((total, pathItem) => {
    const item = asRecord(pathItem);
    return total + (item ? Object.keys(item).filter((key) => methods.has(key)).length : 0);
  }, 0);
}

function asRecord(value: unknown): Record<string, unknown> | null {
  return value && typeof value === 'object' && !Array.isArray(value) ? value as Record<string, unknown> : null;
}

function errorMessage(error: unknown): string {
  const responseMessage = asRecord(asRecord(error)?.response)?.data;
  const apiMessage = asRecord(responseMessage)?.message;
  if (typeof apiMessage === 'string' && apiMessage.trim()) {
    return apiMessage;
  }
  const message = asRecord(error)?.message;
  return typeof message === 'string' && message.trim() ? message : '请求失败，请检查 Swagger 地址或认证信息。';
}

onMounted(async () => {
  await loadProjects();
  if (route.query.create === '1') {
    clearProjectConfigCache();
    openCreate();
    return;
  }
  const editId = Number(route.query.edit);
  if (Number.isSafeInteger(editId) && editId > 0) {
    const project = projects.value.find((item) => item.id === editId);
    if (project) {
      await openConfig(project);
      return;
    }
  }
  if (restoreProjectConfigCache()) {
    return;
  }
});

watch(
  [dialogVisible, activeConfigTab, editing, sourceDrafts, tokenProfiles],
  persistProjectConfigCache,
  { deep: true }
);

watch(
  () => [form.name, form.description, form.basePath, form.icon],
  persistProjectConfigCache
);
</script>
