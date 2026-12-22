<template>
  <div class="window-shell">
    <header class="window-chrome window-drag-region" data-tauri-drag-region @mousedown.left="startDragging" @dblclick.self="toggleMaximize">
      <div class="window-brand" data-tauri-drag-region @mousedown.left.stop="startDragging" @dblclick="toggleMaximize"></div>

      <nav class="window-actions" aria-label="应用操作">
        <button v-if="isDetachedOperation || isStandaloneFlows" type="button" class="window-action detached-return-action" @mousedown.stop @click="closeWindow"><ChevronLeft :size="15" />返回主窗口</button>
        <el-tooltip v-if="!isDetachedOperation && !isStandaloneFlows" content="项目管理" placement="bottom" effect="light" :show-after="0">
          <button type="button" class="window-icon-action window-nav-icon" aria-label="项目管理" @mousedown.stop @click="openProjectManagement"><BriefcaseBusiness :size="16" /></button>
        </el-tooltip>
        <el-tooltip v-if="activeProjectId && !isDetachedOperation && !isStandaloneFlows" content="业务编排" placement="bottom" effect="light" :show-after="0">
          <button type="button" class="window-icon-action window-nav-icon" aria-label="业务编排" @mousedown.stop @click="goFlows"><Workflow :size="16" /></button>
        </el-tooltip>
      </nav>

      <div class="window-right-actions">
        <div v-if="activeProjectId && !isStandaloneFlows" class="window-mode-switch" role="tablist" aria-label="接口查看模式" @mousedown.stop>
          <button type="button" :class="{ active: detailMode === 'docs' }" :aria-pressed="detailMode === 'docs'" @click="changeDetailMode('docs')">文档</button>
          <button type="button" :class="{ active: detailMode === 'debug' }" :aria-pressed="detailMode === 'debug'" @click="changeDetailMode('debug')">调试</button>
        </div>
        <div v-if="activeProjectId" class="window-workspace-controls" @mousedown.stop>
          <div class="window-context-control window-environment-control" :class="{ 'is-open': sourceDropdownOpen }" :title="`环境检测：${activeSourceName || '未选择环境'}`">
            <el-select v-model="activeSourceId" aria-label="环境检测" class="window-context-select" popper-class="window-context-popper window-environment-popper" :teleported="true" :offset="0" :show-arrow="false" :fit-input-width="true" placeholder="环境" @visible-change="sourceDropdownOpen = $event" @change="changeSourceValue">
              <template #prefix>
                <Server :size="14" />
                <span class="window-status-dot" :class="activeSourceStatus" :title="activeSourceStatusTitle" aria-label="当前环境状态"></span>
              </template>
              <el-option v-for="source in sources" :key="source.id" :label="source.name" :value="String(source.id)">
                <div class="window-source-option">
                  <span class="window-status-dot" :class="sourceStatusClass(source)" aria-hidden="true"></span>
                  <span class="window-source-option-name">{{ source.name }}</span>
                  <span class="window-source-option-status">{{ sourceStatusLabel(source) }}</span>
                  <button type="button" class="window-option-refresh" :class="{ 'is-refreshing': refreshingSources.has(source.id) }" :disabled="refreshingSources.has(source.id) || !source.enabled" :aria-label="`刷新环境 ${source.name}`" :title="source.enabled ? '刷新环境状态' : '环境已停用'" @mousedown.stop.prevent @click.stop="refreshSource(source)"><RefreshCw :size="13" :stroke-width="1.75" /></button>
                </div>
              </el-option>
            </el-select>
          </div>
          <div class="window-context-control window-token-control" :class="{ 'is-open': tokenDropdownOpen }" :title="`鉴权：${activeTokenName || '未选择角色'}`">
            <el-select v-model="activeTokenId" aria-label="角色切换" class="window-context-select" popper-class="window-context-popper window-token-popper" :teleported="true" :offset="0" :show-arrow="false" :fit-input-width="true" placeholder="角色" @visible-change="tokenDropdownOpen = $event" @change="changeTokenValue">
              <template #prefix><UserRoundCog :size="14" /></template>
              <el-option v-for="token in tokens" :key="token.id" :label="token.name" :value="token.id">
                <div class="window-source-option">
                  <span class="window-source-option-name">{{ token.name }}</span>
                  <button v-if="token.mode === 'AUTHENTICATOR'" type="button" class="window-option-refresh" :class="{ 'is-refreshing': refreshingRoles.has(token.id) }" :disabled="refreshingRoles.has(token.id)" :aria-label="`刷新角色 ${token.name} 的 Token`" title="运行认证器并刷新 Token" @mousedown.stop.prevent @click.stop="refreshRole(token)"><RefreshCw :size="13" :stroke-width="1.75" /></button>
                </div>
              </el-option>
            </el-select>
          </div>
        </div>
        <button v-if="!isDetachedOperation && !isStandaloneFlows" type="button" class="window-icon-action" title="刷新当前页面" aria-label="刷新当前页面" @mousedown.stop @click="reloadPage"><RefreshCw :size="15" /></button>
        <button v-if="!isDetachedOperation && !isStandaloneFlows" type="button" class="window-icon-action" title="设置" aria-label="设置" @mousedown.stop @click="openSettings"><Settings :size="15" /></button>
      </div>

      <div class="window-controls" aria-label="窗口控制">
        <button type="button" class="window-control" title="最小化" aria-label="最小化" @mousedown.stop @click="minimize"><Minus :size="16" /></button>
        <button type="button" class="window-control" :title="maximized ? '还原' : '最大化'" :aria-label="maximized ? '还原' : '最大化'" @mousedown.stop @click="toggleMaximize"><component :is="maximized ? Minimize2 : Maximize2" :size="15" /></button>
        <button type="button" class="window-control window-close" title="关闭" aria-label="关闭" @mousedown.stop @click="closeWindow"><X :size="16" /></button>
      </div>
    </header>
    <div class="window-content"><slot /></div>
    <WorkspacePickerDialog v-model="workspacePickerVisible" :active-project-id="activeProjectId" @create="newProject" @edit="editWorkspace" @opened="openWorkspace" />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { getCurrentWindow, type Window } from '@tauri-apps/api/window';
import { ElMessage } from 'element-plus';
import { BriefcaseBusiness, ChevronLeft, Maximize2, Minimize2, Minus, RefreshCw, Server, Settings, UserRoundCog, Workflow, X } from 'lucide-vue-next';
import WorkspacePickerDialog from './WorkspacePickerDialog.vue';
import { api, type Project, type SwaggerSource } from '../api/client';
import { authRolesChanged, authRoleStorageKey, readProjectAuthRoles, saveProjectAuthRoles, type AuthRole } from '../utils/authRoles';

const router = useRouter();
const route = useRoute();
const activeProjectId = ref<number | null>(null);
const activeProject = ref<Project | null>(null);
const currentProjectName = ref('项目管理');
const sources = ref<SwaggerSource[]>([]);
const tokens = ref<AuthRole[]>([]);
const refreshingSources = ref(new Set<number>());
const refreshingRoles = ref(new Set<string>());
const activeSourceId = ref('');
const activeTokenId = ref('');
const sourceDropdownOpen = ref(false);
const tokenDropdownOpen = ref(false);
const activeSourceStatus = ref('idle');
const activeSourceName = ref('');
const activeSourceStatusTitle = ref('尚未检测');
const activeTokenName = ref('');
const detailMode = ref<'docs' | 'debug'>('docs');
const workspacePickerVisible = ref(false);
const maximized = ref(false);
const isDetachedOperation = computed(() => typeof route.query.detachedOperation === 'string' && Boolean(route.query.detachedOperation));
const isStandaloneFlows = computed(() => route.path.endsWith('/flows'));
let appWindow: Window | null = null;
let unlistenResize: (() => void) | null = null;
let sourceHeartbeatTimer: number | null = null;
let sourceHeartbeatInFlight = false;

function syncRoute() {
  const id = Number(route.params.id);
  activeProjectId.value = Number.isSafeInteger(id) && id > 0 ? id : null;
  if (!activeProjectId.value) activeProject.value = null;
}

async function syncProjectTitle() {
  const id = activeProjectId.value;
  if (!id) {
    currentProjectName.value = '项目管理';
    return;
  }
  currentProjectName.value = 'API 工作台';
  try {
    const project = await api.getProject(id);
    if (activeProjectId.value === id) { activeProject.value = project; currentProjectName.value = project.name || 'API 工作台'; }
    const sourceList = await api.listSources(id);
    if (activeProjectId.value !== id) return;
    sources.value = sourceList;
    activeSourceId.value = sourceList.some(source => String(source.id) === activeSourceId.value) ? activeSourceId.value : String(sourceList.find((source) => source.enabled)?.id ?? sourceList[0]?.id ?? '');
    const activeSource = sourceList.find((source) => String(source.id) === activeSourceId.value);
    activeSourceName.value = activeSource?.name || '';
    syncActiveSourceStatus();
    syncRoles();
    void refreshSourceStatuses(id);
    scheduleSourceHeartbeat(id);
  } catch { /* The page still has its own project loading state. */ }
}

function syncRoles() {
  const id = activeProjectId.value;
  if (!id) { tokens.value = []; activeTokenId.value = ''; activeTokenName.value = ''; return; }
  try {
    tokens.value = readProjectAuthRoles(id, sources.value);
    activeTokenId.value = tokens.value.find(role => role.id === activeTokenId.value)?.id || tokens.value[0]?.id || '';
    activeTokenName.value = tokens.value.find(role => role.id === activeTokenId.value)?.name || '';
    window.dispatchEvent(new CustomEvent('workbench-token-change', { detail: activeTokenId.value }));
  } catch { /* Keep the existing selection if persisted roles cannot be read. */ }
}
function handleAuthRolesChange(event: Event) {
  if ((event as CustomEvent<number>).detail === activeProjectId.value) syncRoles();
}
function handleAuthRoleStorage(event: StorageEvent) {
  if (activeProjectId.value && event.key === authRoleStorageKey(activeProjectId.value)) syncRoles();
}

function statusValue(source: typeof sources.value[number]) {
  return source.lastHeartbeatStatus || source.lastFetchStatus || '';
}

function sourceStatusClass(source: typeof sources.value[number]) {
  const status = statusValue(source).toUpperCase();
  return status === 'SUCCESS' ? 'success' : status === 'FAILED' ? 'failed' : 'idle';
}

function sourceStatusLabel(source: typeof sources.value[number]) {
  const status = statusValue(source).toUpperCase();
  return status === 'SUCCESS' ? '在线' : status === 'FAILED' ? '异常' : '未检测';
}

function sourceStatusTitle(source: typeof sources.value[number]) {
  const status = statusValue(source).toUpperCase();
  if (status === 'SUCCESS') return source.lastHeartbeatAt ? '在线 · ' + source.lastHeartbeatAt : '在线';
  if (status === 'FAILED') return source.lastHeartbeatAt ? '异常 · ' + source.lastHeartbeatAt : '检测异常';
  return '尚未检测';
}

function syncActiveSourceStatus() {
  const activeSource = sources.value.find((source) => String(source.id) === activeSourceId.value);
  activeSourceStatus.value = activeSource ? sourceStatusClass(activeSource) : 'idle';
  activeSourceStatusTitle.value = activeSource ? sourceStatusTitle(activeSource) : '尚未检测';
}

async function refreshSourceStatuses(projectId: number) {
  if (sourceHeartbeatInFlight || activeProjectId.value !== projectId) return;
  sourceHeartbeatInFlight = true;
  try {
    const latest = await api.heartbeatSources(projectId);
    if (activeProjectId.value === projectId) {
      sources.value = latest;
      syncActiveSourceStatus();
    }
  } catch {
    // Keep the last known per-source state when a heartbeat request fails.
  } finally {
    sourceHeartbeatInFlight = false;
  }
}

async function refreshSource(source: SwaggerSource) {
  const projectId = activeProjectId.value;
  if (!projectId || !source.enabled || refreshingSources.value.has(source.id)) return;
  refreshingSources.value.add(source.id);
  try {
    const latest = await api.heartbeatSources(projectId, source.id);
    if (activeProjectId.value !== projectId) return;
    // Merge only this row so simultaneous refreshes cannot replace each other's status.
    const refreshed = latest.find(item => item.id === source.id);
    if (refreshed) sources.value = sources.value.map(item => item.id === source.id ? refreshed : item);
    syncActiveSourceStatus();
    if (refreshed?.lastHeartbeatStatus === 'FAILED') ElMessage.error(`环境 ${source.name} 检测异常`);
    else ElMessage.success(`环境 ${source.name} 状态已刷新`);
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : String(error));
  } finally { refreshingSources.value.delete(source.id); }
}

async function refreshRole(role: AuthRole) {
  const projectId = activeProjectId.value;
  if (!projectId || role.mode !== 'AUTHENTICATOR' || refreshingRoles.value.has(role.id)) return;
  if (!role.authenticatorProfileId && !role.legacySourceId) { ElMessage.warning('请先在授权认证中选择认证器参数方案并保存角色'); return; }
  refreshingRoles.value.add(role.id);
  try {
    const input = { ...role.callInput };
    if (role.account?.trim() && input.account === undefined) input.account = role.account.trim();
    const result = await api.resolveAuthenticatorToken(projectId, {
      input, tokenHeader: role.header || 'Authorization',
      profileId: role.authenticatorProfileId,
      sourceId: role.authenticatorProfileId ? undefined : role.legacySourceId
    });
    // Re-read to preserve role edits made while the authenticator was running.
    const latest = readProjectAuthRoles(projectId, activeProjectId.value === projectId ? sources.value : []);
    const current = latest.find(item => item.id === role.id);
    if (!current || current.mode !== role.mode || current.authenticatorProfileId !== role.authenticatorProfileId || current.legacySourceId !== role.legacySourceId || current.header !== role.header || current.account !== role.account || JSON.stringify(current.callInput) !== JSON.stringify(role.callInput)) {
      ElMessage.warning('角色配置已变更，请重新刷新'); return;
    }
    Object.assign(current, { token: result.token, header: result.tokenHeader || current.header, refreshedAt: result.refreshedAt });
    saveProjectAuthRoles(projectId, latest);
    ElMessage.success(`角色 ${role.name} 的 Token 已刷新并应用`);
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : String(error));
  } finally { refreshingRoles.value.delete(role.id); }
}

function scheduleSourceHeartbeat(projectId: number) {
  if (sourceHeartbeatTimer !== null) window.clearInterval(sourceHeartbeatTimer);
  sourceHeartbeatTimer = window.setInterval(() => {
    if (activeProjectId.value === projectId) void refreshSourceStatuses(projectId);
  }, 60_000);
}

function changeSourceValue(value: string) {
  activeSourceId.value = value;
  const activeSource = sources.value.find((source) => String(source.id) === value);
  activeSourceName.value = activeSource?.name || '';
  syncActiveSourceStatus();
  window.dispatchEvent(new CustomEvent('workbench-source-change', { detail: value }));
}

function changeTokenValue(value: string) {
  activeTokenId.value = value;
  activeTokenName.value = tokens.value.find((token) => token.id === value)?.name || '';
  window.dispatchEvent(new CustomEvent('workbench-token-change', { detail: value }));
}

async function resolveWindow() {
  appWindow = getCurrentWindow();
  try {
    maximized.value = await appWindow.isMaximized();
  } catch { /* Browser preview or an unsupported window state. */ }
  try {
    unlistenResize = await appWindow.onResized(() => { void syncMaximized(); });
  } catch { /* Browser preview has no native resize events. */ }
}

async function syncMaximized() {
  try { maximized.value = await appWindow?.isMaximized() ?? false; } catch { /* Ignore stale window handles. */ }
}

async function startDragging(event?: MouseEvent) {
  if (event && event.button !== 0) return;
  try { await appWindow?.startDragging(); } catch { /* Browser preview has no native window. */ }
}

async function minimize() {
  try { await appWindow?.minimize(); } catch (error) { console.warn('Unable to minimize native window', error); }
}
async function toggleMaximize() {
  try {
    if (!appWindow) return;
    if (maximized.value) {
      await appWindow.unmaximize();
    } else {
      await appWindow.maximize();
    }
    await syncMaximized();
  } catch (error) { console.warn('Unable to change native window state', error); }
}
async function closeWindow() {
  try { await appWindow?.close(); } catch (error) { console.warn('Unable to close native window', error); }
}
function newProject() { router.push('/projects?create=1'); }
function editWorkspace(project: Project) { router.push(`/projects?edit=${project.id}`); }
async function openWorkspace(project: Project, mode: 'current' | 'window') {
  if (mode === 'current') await router.push(`/projects/${project.id}`);
}
function goFlows() {
  if (activeProjectId.value) window.dispatchEvent(new CustomEvent('workbench-window-action', { detail: 'flows' }));
}
function reloadPage() { window.location.reload(); }
function openSettings() { window.dispatchEvent(new CustomEvent('workbench-window-action', { detail: 'settings' })); }
function openProjectManagement() {
  if (activeProjectId.value) {
    window.dispatchEvent(new CustomEvent('workbench-window-action', { detail: 'project-management' }));
  } else {
    router.push('/projects');
  }
}
function changeDetailMode(mode: 'docs' | 'debug') {
  detailMode.value = mode;
  sessionStorage.setItem(`swagger-translation:detail-mode:${activeProjectId.value ?? 'workspace'}`, mode);
  window.dispatchEvent(new CustomEvent('workbench-detail-mode-change', { detail: mode }));
}
function handleDetailModeState(event: Event) {
  const mode = (event as CustomEvent<'docs' | 'debug'>).detail;
  if (mode === 'docs' || mode === 'debug') detailMode.value = mode;
}

function handleSourcesChange() {
  if (activeProjectId.value) void syncProjectTitle();
}

onMounted(() => {
  syncRoute();
  const storedMode = sessionStorage.getItem(`swagger-translation:detail-mode:${Number(route.params.id) || 'workspace'}`);
  if (storedMode === 'docs' || storedMode === 'debug') detailMode.value = storedMode;
  if (isDetachedOperation.value) detailMode.value = 'docs';
  void syncProjectTitle();
  void resolveWindow();
  window.addEventListener('workbench-detail-mode-state', handleDetailModeState);
  window.addEventListener('workbench-sources-change', handleSourcesChange);
  window.addEventListener(authRolesChanged, handleAuthRolesChange);
  window.addEventListener('storage', handleAuthRoleStorage);
});
watch(() => route.params.id, () => { syncRoute(); activeSourceId.value = ''; activeTokenId.value = ''; void syncProjectTitle(); });
onUnmounted(() => {
  unlistenResize?.();
  if (sourceHeartbeatTimer !== null) window.clearInterval(sourceHeartbeatTimer);
  window.removeEventListener('workbench-detail-mode-state', handleDetailModeState);
  window.removeEventListener('workbench-sources-change', handleSourcesChange);
  window.removeEventListener(authRolesChanged, handleAuthRolesChange);
  window.removeEventListener('storage', handleAuthRoleStorage);
});
</script>

<style scoped>
.window-shell { display: grid; grid-template-rows: var(--window-toolbar-height) minmax(0, 1fr); height: 100vh; overflow: hidden; background: #fff; }
.window-chrome { display: flex; align-items: center; min-width: 0; height: var(--window-toolbar-height); min-height: var(--window-toolbar-height); border-bottom: 1px solid #dfe4eb; background: #f5f6f8; color: #344054; user-select: none; }
.window-brand, .window-actions, .window-right-actions { display: flex; align-items: center; height: 100%; }
.window-brand { gap: 8px; width: 0; min-width: 0; padding: 0; color: #263445; }
.window-brand-mark { display: grid; width: 24px; height: 24px; place-items: center; overflow: hidden; border: 1px solid #cad2dc; border-radius: 6px; background: #fff; }
.window-brand-mark img { display: block; width: 20px; height: 20px; object-fit: contain; }
.window-brand-title { display: block; max-width: 148px; overflow: hidden; color: #263445; font-size: 12px; font-weight: 650; text-overflow: ellipsis; white-space: nowrap; }
.window-actions { gap: 2px; min-width: 0; overflow: hidden; }
.window-action, .window-control { display: inline-flex; align-items: center; justify-content: center; gap: 6px; height: var(--control-height); border: 0; background: transparent; color: #475467; cursor: pointer; font: inherit; }
.window-icon-action { display: inline-flex; width: var(--control-height); height: var(--control-height); align-items: center; justify-content: center; border: 0; border-radius: var(--control-radius); background: transparent; color: #475467; cursor: pointer; font: inherit; transition: background-color 160ms ease, color 160ms ease; }
.window-action { padding: 0 10px; white-space: nowrap; font-size: 12px; }
.window-action:hover { border-radius: 5px; background: #e9edf3; color: #1f2937; }
.window-nav-icon { flex: 0 0 var(--control-height); }
.detached-return-action { color: var(--primary); }
.window-icon-action:hover { background: var(--primary-soft); color: var(--primary); }
.window-right-actions { gap: 9px; min-width: 84px; margin-left: auto; padding-right: 9px; }
.window-mode-switch { display: inline-flex; align-items: center; height: var(--control-height); padding: 2px 3px; border: 1px solid #d7dde7; border-radius: 8px; background: #fff; }
.window-mode-switch button { min-width: 50px; height: 26px; border: 0; border-radius: 6px; background: transparent; color: #667085; cursor: pointer; font: inherit; font-size: 12px; font-weight: 600; }
.window-mode-switch button.active { background: var(--primary-soft); color: var(--primary); }
.window-workspace-controls { display: flex; align-items: center; gap: 9px; }
.window-context-control { display: inline-flex; box-sizing: border-box; align-items: center; height: var(--control-height); color: #667085; }
.window-environment-control { width: var(--environment-control-width); }
.window-token-control { width: var(--token-control-width); }
.window-context-select { min-width: 0; width: 100%; height: var(--control-height); }
.window-context-control :deep(.el-select__wrapper) { box-sizing: border-box; min-height: var(--control-height); height: var(--control-height); padding: 0 9px; border: 1px solid #d7dde7; border-radius: var(--control-radius); background: #fff; box-shadow: none !important; transition: border-color 160ms ease, box-shadow 160ms ease; }
.window-context-control :deep(.el-select__wrapper.is-focused) { border-color: var(--primary-light); box-shadow: none !important; }
.window-context-control.is-open :deep(.el-select__wrapper) { border-color: var(--primary-light); border-bottom-color: transparent; border-radius: var(--control-radius) var(--control-radius) 0 0; }
.window-context-control :deep(.el-select__prefix) { display: inline-flex; align-items: center; gap: 6px; color: #667085; }
.window-context-control :deep(.el-select__selected-item), .window-context-control :deep(.el-select__placeholder) { color: #475467; font-size: 12px; }
.window-context-control :deep(.el-select__suffix) { color: #7a8799; }
.window-status-dot { width: 7px; height: 7px; flex: 0 0 7px; border-radius: 50%; background: #98a2b3; }
.window-status-dot.ok, .window-status-dot.success, .window-status-dot.passed { background: #22a06b; }
.window-status-dot.failed, .window-status-dot.error { background: #d9535f; }
.window-status-dot.warning { background: #d99020; }
.window-source-option { display: flex; align-items: center; gap: 8px; min-width: 0; width: 100%; }
.window-source-option .window-status-dot { width: 8px; height: 8px; flex-basis: 8px; }
.window-source-option-name { min-width: 0; flex: 1; overflow: hidden; color: #344054; text-overflow: ellipsis; white-space: nowrap; }
.window-source-option-status { flex: 0 0 auto; color: #8b96a6; font-size: 11px; }
.window-icon-action { width: var(--control-height); padding: 0; }
.window-controls { display: flex; align-items: stretch; height: 100%; margin-left: 4px; }
.window-control { width: 40px; height: var(--window-toolbar-height); padding: 0; }
.window-control:hover { background: #e5e9ef; }
.window-close:hover { background: #d9535f; color: #fff; }
.window-content { min-width: 0; min-height: 0; overflow: hidden; }
</style>
