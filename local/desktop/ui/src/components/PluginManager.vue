<template>
  <section v-loading="loading" class="plugin-manager">
    <div class="settings-section-heading">
      <div><h2>认证器管理</h2><p>导入 JS 工具，为同一个插件配置多套参数。认证器读取 result.token，流程可以取任意 result 字段。</p></div>
      <div class="plugin-actions"><input ref="fileInput" type="file" accept=".js,.mjs" hidden @change="importFile" /><el-button @click="fileInput?.click()">导入 JS</el-button><el-button type="primary" @click="openEditor()">粘贴代码</el-button></div>
    </div>
    <el-alert v-if="loadError" :title="loadError" type="error" :closable="false" /><el-button v-if="loadError" @click="load">重试加载</el-button>
    <div class="plugin-layout">
      <aside class="plugin-list">
        <button v-for="plugin in plugins" :key="plugin.manifest.id" class="plugin-card" :class="{ selected: selectedId === plugin.manifest.id }" @click="selectPlugin(plugin.manifest.id)">
          <strong>{{ plugin.manifest.name }}</strong><span>{{ plugin.manifest.version }} · {{ plugin.enabled ? '已启用' : '已停用' }}</span><small>{{ plugin.manifest.description || plugin.manifest.id }}</small>
        </button>
        <el-empty v-if="!plugins.length && !loading" description="暂无插件" :image-size="60" />
        <el-button @click="openTemplate">两阶段 SSO 样例</el-button>
      </aside>
      <div v-if="selectedPlugin" class="plugin-detail">
        <div class="plugin-detail-head"><div><strong>{{ selectedPlugin.manifest.name }}</strong><span>{{ selectedPlugin.manifest.id }}</span></div><div class="plugin-actions"><el-button @click="openEditor(selectedPlugin)">查看 / 更新代码</el-button><el-button @click="exportPlugin">导出 JS</el-button><el-button @click="togglePlugin">{{ selectedPlugin.enabled ? '停用' : '启用' }}</el-button><el-button type="danger" plain @click="removePlugin">删除</el-button></div></div>
        <div class="plugin-profile-heading"><h3>参数方案</h3><el-button type="primary" plain @click="newProfile">新建方案</el-button></div>
        <div class="plugin-profile-list">
          <button v-for="profile in selectedProfiles" :key="profile.id" :class="{ selected: draft.id === profile.id }" @click="editProfile(profile)"><strong>{{ profile.name }}</strong></button>
          <p v-if="!selectedProfiles.length" class="settings-muted">新建参数方案后，即可在环境的认证器下拉框中选择。</p>
        </div>
        <article v-if="editing" class="settings-inline-card plugin-profile-editor">
          <div class="settings-inline-card-head"><el-input v-model="draft.name" placeholder="方案名称，例如测试环境 / 管理员" /></div>
          <div class="settings-inline-grid">
              <label v-for="parameter in configurableParameters" :key="parameter.key">
              <span>{{ parameter.label }}<b v-if="parameter.required" class="plugin-required"> *</b></span>
              <el-switch v-if="parameter.type === 'boolean'" :model-value="Boolean(draft.params[parameter.key])" @update:model-value="draft.params[parameter.key] = Boolean($event)" />
              <el-input-number v-else-if="parameter.type === 'number'" :model-value="numberValue(parameter.key)" @update:model-value="setNumber(parameter.key, $event)" />
              <el-input v-else :model-value="stringValue(parameter.key)" :type="parameter.type === 'secret' ? 'password' : 'text'" :show-password="parameter.type === 'secret'" :placeholder="parameter.type === 'secret' && draft.secretKeys.includes(parameter.key) ? '已保存到系统凭据库；留空保留' : parameter.description || parameter.key" @update:model-value="draft.params[parameter.key] = $event" />
              <small v-if="parameter.description">{{ parameter.description }}</small>
              <el-checkbox v-if="parameter.type === 'secret' && draft.secretKeys.includes(parameter.key)" :model-value="draft.clearSecrets.includes(parameter.key)" @change="clearSecret(parameter.key, Boolean($event))">清除此凭据</el-checkbox>
            </label>
          </div>
          <p v-if="!configurableParameters.length" class="settings-muted">这个插件无需配置参数。</p>
          <div class="plugin-actions"><el-button type="primary" :loading="saving" @click="saveProfile">保存方案</el-button><el-button v-if="draft.id" @click="copyProfile">复制为新方案</el-button><el-button v-if="draft.id" type="danger" plain @click="removeProfile">删除方案</el-button></div>
          <div class="plugin-run">
            <h3>试运行</h3><p class="settings-muted">填写调用输入，结果统一显示为 result.xxx。运行前会保存当前方案。</p>
            <ToolInputFields v-if="callFields.length" v-model="callInput" :fields="callFields" />
            <el-input v-else v-model="runInput" type="textarea" :rows="4" spellcheck="false" aria-label="工具运行输入 JSON" />
            <div class="plugin-actions"><el-button type="primary" :loading="running" :disabled="!selectedPlugin.enabled" @click="run">保存并运行</el-button></div>
            <el-alert v-if="runError" :title="runError" type="error" :closable="false" />
            <pre v-if="output" class="plugin-result">{{ formattedOutput }}</pre>
            <p v-if="output" class="settings-muted">流程取值：<code>${nodes.工具节点ID.result.字段名}</code></p>
          </div>
        </article>
      </div>
    </div>
    <el-dialog v-model="editorVisible" title="JS 插件代码" width="min(920px, 90vw)" append-to-body>
      <p class="settings-muted">代码声明 globalThis.plugin、参数列表与 execute 函数。相同插件 ID 会更新代码，已有参数方案继续复用。</p>
      <el-input v-model="script" type="textarea" :rows="22" spellcheck="false" class="plugin-code" aria-label="JS 插件代码" />
      <el-alert v-if="importError" :title="importError" type="error" :closable="false" />
      <template #footer><el-button @click="editorVisible = false">取消</el-button><el-button type="primary" :loading="importing" @click="importCode">校验并导入</el-button></template>
    </el-dialog>
  </section>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { api, type ToolPlugin, type ToolProfile, type ToolOutput } from '../api/client';
import ToolInputFields from './ToolInputFields.vue';
import { withInputDefaults } from '../utils/toolInputs';

const emit = defineEmits<{ changed: [] }>();
const plugins = ref<ToolPlugin[]>([]);
const profiles = ref<ToolProfile[]>([]);
const loading = ref(false);
const loadError = ref('');
const selectedId = ref('');
const selectedPlugin = computed(() => plugins.value.find(item => item.manifest.id === selectedId.value));
const configurableParameters = computed(() => selectedPlugin.value?.manifest.parameters.filter(parameter => parameter.configurable !== false) || []);
const callFields = computed(() => selectedPlugin.value?.manifest.inputs || []);
const callInput = ref<Record<string, unknown>>({});
const selectedProfiles = computed(() => profiles.value.filter(item => item.pluginId === selectedId.value));
const fileInput = ref<HTMLInputElement>();
const editorVisible = ref(false);
const script = ref('');
const importing = ref(false);
const importError = ref('');
const editing = ref(false);
const draft = reactive<ToolProfile & { clearSecrets: string[] }>({ id: 0, pluginId: '', name: '', params: {}, secretKeys: [], clearSecrets: [] });
const saving = ref(false);
const running = ref(false);
const runInput = ref('{}');
const output = ref<ToolOutput>();
const runError = ref('');
const formattedOutput = computed(() => JSON.stringify(output.value, null, 2));
function message(error: unknown) { return error instanceof Error ? error.message : String(error); }
function resetOutput() { output.value = undefined; runError.value = ''; }
async function load() {
  loading.value = true; loadError.value = '';
  try { [plugins.value, profiles.value] = await Promise.all([api.listToolPlugins(), api.listToolProfiles()]); if (!plugins.value.some(item => item.manifest.id === selectedId.value)) selectPlugin(plugins.value[0]?.manifest.id || ''); }
  catch (error) { loadError.value = message(error); }
  finally { loading.value = false; }
}
function selectPlugin(id: string) { selectedId.value = id; editing.value = false; callInput.value = {}; runInput.value = '{}'; resetOutput(); }
async function changed() { await load(); emit('changed'); window.dispatchEvent(new CustomEvent('workbench-tools-change')); }
async function openEditor(plugin?: ToolPlugin) { script.value = plugin?.script || await api.toolTemplate(); importError.value = ''; editorVisible.value = true; }
async function openTemplate() { try { await openEditor(); } catch (error) { ElMessage.error(message(error)); } }
async function importFile(event: Event) {
  const input = event.target as HTMLInputElement; const file = input.files?.[0]; if (!file) return;
  try { if (file.size > 256 * 1024) throw new Error('插件文件不能超过 256 KiB'); script.value = await file.text(); importError.value = ''; editorVisible.value = true; }
  catch (error) { ElMessage.error(message(error)); }
  finally { input.value = ''; }
}
async function importCode() {
  importing.value = true; importError.value = '';
  try { const imported = await api.importToolPlugin(script.value); selectedId.value = imported.manifest.id; editing.value = false; resetOutput(); editorVisible.value = false; await changed(); ElMessage.success('插件已导入，立即生效'); }
  catch (error) { importError.value = message(error); }
  finally { importing.value = false; }
}
function exportPlugin() {
  if (!selectedPlugin.value) return;
  const url = URL.createObjectURL(new Blob([selectedPlugin.value.script], { type: 'text/javascript;charset=utf-8' }));
  const link = document.createElement('a'); link.href = url; link.download = `${selectedId.value}.js`; link.click(); URL.revokeObjectURL(url);
}
async function togglePlugin() { if (!selectedPlugin.value) return; try { await api.setToolPluginEnabled(selectedId.value, !selectedPlugin.value.enabled); resetOutput(); await changed(); } catch (error) { ElMessage.error(message(error)); } }
async function removePlugin() {
  try { await ElMessageBox.confirm('删除插件后无法运行，已有参数方案需要先删除。', '删除插件', { type: 'warning' }); await api.deleteToolPlugin(selectedId.value); editing.value = false; await changed(); }
  catch (error) { if (error !== 'cancel' && error !== 'close') ElMessage.error(message(error)); }
}
function newProfile() {
  const params: ToolProfile['params'] = {};
  for (const p of selectedPlugin.value?.manifest.parameters || []) { if (p.default !== undefined && p.default !== null) params[p.key] = p.default; }
  Object.assign(draft, { id: 0, pluginId: selectedId.value, name: '', params, secretKeys: [], clearSecrets: [] }); editing.value = true; resetOutput();
}
function editProfile(profile: ToolProfile) { Object.assign(draft, JSON.parse(JSON.stringify(profile)), { clearSecrets: [] }); editing.value = true; resetOutput(); }
function copyProfile() { draft.id = 0; draft.name += '（副本）'; draft.secretKeys = []; draft.clearSecrets = []; resetOutput(); }
function stringValue(key: string) { return String(draft.params[key] ?? ''); }
function numberValue(key: string) { const value = draft.params[key]; return typeof value === 'number' ? value : undefined; }
function setNumber(key: string, value: number | undefined) { if (value === undefined) delete draft.params[key]; else draft.params[key] = value; }
function clearSecret(key: string, value: boolean) { draft.clearSecrets = value ? [...new Set([...draft.clearSecrets, key])] : draft.clearSecrets.filter(item => item !== key); }
async function persistProfile() {
  const payload = { pluginId: selectedId.value, name: draft.name, params: { ...draft.params }, clearSecrets: draft.clearSecrets };
  const saved = draft.id ? await api.updateToolProfile(draft.id, payload) : await api.createToolProfile(payload);
  Object.assign(draft, saved, { clearSecrets: [] }); await changed(); return saved;
}
async function saveProfile() { saving.value = true; try { await persistProfile(); resetOutput(); ElMessage.success('参数方案已保存'); } catch (error) { ElMessage.error(message(error)); } finally { saving.value = false; } }
async function removeProfile() {
  try { await ElMessageBox.confirm('删除此参数方案？正在使用的环境必须先解除选择。', '删除方案', { type: 'warning' }); await api.deleteToolProfile(draft.id); editing.value = false; resetOutput(); await changed(); }
  catch (error) { if (error !== 'cancel' && error !== 'close') ElMessage.error(message(error)); }
}
async function run() {
  resetOutput(); running.value = true;
  try { const input = callFields.value.length ? withInputDefaults(callFields.value, callInput.value) : JSON.parse(runInput.value); if (!input || typeof input !== 'object' || Array.isArray(input)) throw new Error('运行输入必须为 JSON 对象'); const saved = await persistProfile(); output.value = await api.runToolProfile(saved.id, input); }
  catch (error) { runError.value = message(error); }
  finally { running.value = false; }
}
onMounted(load);
</script>

<style scoped>
.settings-section-heading { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; flex-wrap: wrap; margin-bottom: 18px; }
.settings-section-heading h2 { margin: 0; color: var(--text-primary); font-size: 16px; line-height: 1.4; }
.settings-section-heading p { margin: 4px 0 0; color: var(--text-muted); font-size: 12px; line-height: 1.5; }
.settings-muted { color: var(--text-muted, #8b96a6); font-size: 12px; line-height: 1.5; }
.settings-inline-card { display: grid; gap: 12px; border: 1px solid var(--border-default, #e1e4ef); border-radius: 8px; background: #fff; }
.settings-inline-card-head { display: flex; align-items: center; gap: 12px; }
.settings-inline-card-head :deep(.el-input) { flex: 1; min-width: 0; }
.settings-inline-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.settings-inline-grid label { color: var(--text-secondary); font-size: 12px; }
.plugin-layout { display: grid; grid-template-columns: 230px minmax(0, 1fr); gap: 24px; }
.plugin-list, .plugin-detail { min-width: 0; }
.plugin-card { display: flex; flex-direction: column; gap: 8px; text-align: left; width: 100%; padding: 16px; margin-bottom: 12px; border: 1px solid var(--border-color, #e1e4ef); border-radius: 10px; background: var(--panel-bg, #fff); color: inherit; cursor: pointer; }
.plugin-card.selected, .plugin-profile-list button.selected { border-color: #7856ff; background: rgba(120, 86, 255, .07); }
.plugin-card span, .plugin-card small, .plugin-detail-head span, label small { color: #929aaa; font-size: 12px; overflow-wrap: anywhere; }
.plugin-detail-head { display: flex; justify-content: space-between; gap: 16px; flex-wrap: wrap; padding-bottom: 18px; border-bottom: 1px solid #e1e4ef; }
.plugin-detail-head > div:first-child { display: flex; flex-direction: column; gap: 8px; }
.plugin-actions { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
.plugin-actions :deep(.el-button + .el-button) { margin-left: 0; }
.plugin-profile-heading { display: flex; justify-content: space-between; align-items: center; margin-top: 18px; }
.plugin-profile-list { display: flex; gap: 10px; flex-wrap: wrap; margin-bottom: 20px; }
.plugin-profile-list button { display: flex; flex-direction: column; gap: 6px; cursor: pointer; background: transparent; color: inherit; border: 1px solid #e1e4ef; border-radius: 8px; padding: 10px 14px; text-align: left; }
.plugin-profile-editor { padding: 20px; }
.plugin-profile-editor label { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
.plugin-required { color: #df5364; }
.plugin-run { margin-top: 22px; padding-top: 16px; border-top: 1px solid #e1e4ef; }
.plugin-run .plugin-actions { margin: 14px 0; }
.plugin-result { overflow: auto; max-height: 420px; padding: 14px; background: rgba(120,86,255,.05); border-radius: 8px; font-size: 13px; }
.plugin-code :deep(textarea), .plugin-result { font-family: Consolas, monospace; }
@media (max-width: 1100px) { .plugin-layout { grid-template-columns: 1fr; } .plugin-list { display: flex; gap: 10px; flex-wrap: wrap; } .plugin-card { width: 220px; } }
@media (max-width: 700px) { .settings-inline-grid { grid-template-columns: 1fr; } }
</style>
