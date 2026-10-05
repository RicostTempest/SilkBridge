<template>
  <main class="flow-page" :class="{ 'is-embedded': embedded }">
    <header v-if="!embedded" class="page-header">
      <div>
        <el-button link @click="router.push('/projects')">← 项目列表</el-button>
        <h1 class="page-title">{{ project?.name || '项目' }} · 流程编排</h1>
        <p class="page-subtitle">创建可复测的 API 路径，查看每个节点的输入、输出和执行状态。</p>
      </div>
      <div class="toolbar">
        <el-button @click="router.push(`/projects/${id}`)">API 工作台</el-button>
        <el-button type="primary" @click="newFlow">新建流程</el-button>
      </div>
    </header>
    <div class="flow-layout">
      <section class="panel flow-list">
        <div class="panel-header"><h2 class="panel-title">流程</h2><el-button text @click="loadFlows">刷新</el-button></div>
        <button v-for="flow in flows" :key="flow.id" class="flow-list-item" :class="{ active: selected?.id === flow.id }" @click="selectFlow(flow)">
          <strong>{{ flow.name }}</strong><span>{{ flow.description || '未填写说明' }}</span><small>更新于 {{ flow.updatedAt }}</small>
        </button>
        <el-empty v-if="!flows.length" description="还没有流程，创建一个开始编排" />
      </section>
      <section class="panel flow-editor">
        <div class="panel-header">
          <h2 class="panel-title">{{ selected ? '编辑流程' : '新建流程' }}</h2>
          <div class="toolbar" v-if="selected">
            <el-button :loading="validating" @click="validate">校验</el-button>
            <el-button type="primary" :loading="running" @click="saveAndRun">保存并运行</el-button>
            <el-button type="danger" plain @click="removeFlow">删除</el-button>
          </div>
          <div class="toolbar" v-else><el-button type="primary" @click="save">保存流程</el-button></div>
        </div>
          <div class="flow-form">
          <el-input v-model="form.name" placeholder="流程名称" />
          <el-input v-model="form.description" placeholder="说明（可选）" />
          <div class="graph-heading">
            <div><strong>流程图</strong><span>拖动节点布局，连接端口建立依赖；条件节点按 true / false 分支执行</span></div>
            <div class="toolbar">
              <el-select v-model="newNodeType" style="width: 190px" aria-label="新节点类型">
                <el-option v-for="type in nodeTypes" :key="type" :label="type" :value="type" />
              </el-select>
              <el-button @click="addNode">添加节点</el-button>
              <el-button type="danger" plain :disabled="!selectedNode" @click="removeSelectedNode">删除选中节点</el-button>
              <el-button type="danger" plain :disabled="!selectedEdgeId" @click="removeSelectedEdge">删除选中连线</el-button>
              <el-tag v-if="graphNodes.length" effect="plain">{{ graphNodes.length }} 个节点</el-tag>
            </div>
          </div>
          <div v-if="graphError" class="graph-error">{{ graphError }}</div>
          <div v-else-if="graphNodes.length" class="flow-graph">
            <VueFlow :nodes="graphNodes" :edges="graphEdges" :nodes-draggable="true" :nodes-connectable="true" :elements-selectable="true" fit-view-on-init @connect="connectNodes" @node-drag-stop="persistNodePosition" @node-click="selectGraphNode" @edge-click="selectGraphEdge">
              <template #node-default="{ data }">
                <div class="flow-node-card" :class="`is-${data.status || 'idle'}`">
                  <Handle type="target" :position="Position.Top" />
                  <span class="flow-node-type">{{ data.type }}</span>
                  <strong>{{ data.label }}</strong>
                  <small>{{ data.statusLabel }}</small>
                  <template v-if="data.type === 'CONDITION'"><span class="condition-label condition-true">true</span><span class="condition-label condition-false">false</span><Handle type="source" id="true" :position="Position.Bottom" class="condition-handle handle-true" /><Handle type="source" id="false" :position="Position.Bottom" class="condition-handle handle-false" /></template>
                  <Handle v-else type="source" :position="Position.Bottom" />
                </div>
              </template>
            </VueFlow>
          </div>
          <div v-if="selectedNode" class="node-inspector">
            <div class="node-inspector-heading"><strong>{{ selectedNode.id }} · {{ selectedNode.type }}</strong><el-button link @click="selectedNodeId = ''">收起</el-button></div>
            <el-tabs>
              <el-tab-pane label="节点配置"><el-input v-model="selectedConfigText" type="textarea" :rows="8" spellcheck="false" /><el-button class="config-apply" type="primary" @click="applySelectedConfig">应用配置</el-button></el-tab-pane>
              <el-tab-pane label="完整定义"><pre>{{ prettyNode(selectedNode) }}</pre></el-tab-pane>
              <el-tab-pane v-if="selectedNodeResult" label="执行数据"><pre>{{ prettyNode(selectedNodeResult) }}</pre></el-tab-pane>
            </el-tabs>
          </div>
          <label>流程定义 JSON</label>
          <el-input v-model="form.definition" type="textarea" :rows="17" spellcheck="false" />
          <label>运行输入 JSON</label>
          <el-input v-model="form.input" type="textarea" :rows="5" spellcheck="false" />
          <el-alert v-if="message" :title="message" :type="messageType" :closable="false" show-icon />
        </div>
        <section v-if="result" class="run-result">
          <div class="panel-header"><h3 class="panel-title">本次运行 · {{ result.run.status }} · {{ result.run.durationMs ?? 0 }} ms</h3><span>运行 #{{ result.run.id }}</span></div>
          <el-table :data="result.nodes" stripe>
            <el-table-column prop="nodeId" label="节点" width="130" />
            <el-table-column prop="nodeType" label="类型" width="160" />
            <el-table-column prop="status" label="状态" width="110" />
            <el-table-column prop="durationMs" label="耗时(ms)" width="100" />
            <el-table-column label="输入 / 输出" min-width="300">
              <template #default="{ row }"><details><summary>查看节点数据</summary><pre>{{ prettyNode(row) }}</pre></details></template>
            </el-table-column>
          </el-table>
        </section>
      </section>
    </div>
    <section v-if="selected" class="panel history-panel">
      <div class="panel-header"><h2 class="panel-title">运行历史</h2><el-button text @click="loadRuns">刷新</el-button></div>
      <el-table :data="runs" stripe @row-click="openRun">
        <el-table-column prop="id" label="运行 ID" width="110" />
        <el-table-column prop="status" label="结果" width="120" />
        <el-table-column prop="startedAt" label="开始时间" width="220" />
        <el-table-column prop="durationMs" label="耗时(ms)" width="120" />
        <el-table-column prop="error" label="错误" />
      </el-table>
    </section>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { ElMessage, ElMessageBox } from 'element-plus';
import { Handle, Position, VueFlow, type Connection, type Edge, type Node } from '@vue-flow/core';
import '@vue-flow/core/dist/style.css';
import '@vue-flow/core/dist/theme-default.css';
import { api, type ApiFlow, type FlowRun, type Project, type SwaggerSource } from '../api/client';

const props = defineProps<{ id?: string; embedded?: boolean }>();
const route = useRoute();
const router = useRouter();
const id = Number(props.id || route.params.id);
const project = ref<Project>();
const sources = ref<SwaggerSource[]>([]);
const flows = ref<ApiFlow[]>([]);
const selected = ref<ApiFlow>();
const runs = ref<FlowRun[]>([]);
const result = ref<{ run: FlowRun; nodes: Record<string, unknown>[] }>();
const validating = ref(false);
const running = ref(false);
const message = ref('');
const messageType = ref<'success' | 'error' | 'warning' | 'info'>('info');
const emptyDefinition = { version: 1, nodes: [{ id: 'set', type: 'SET_VARIABLE', config: { name: 'message', value: '${input.message}' } }, { id: 'assert', type: 'ASSERT', config: { left: '${vars.message}', operator: 'not_null' } }] };
const form = reactive({ name: '', description: '', definition: JSON.stringify(emptyDefinition, null, 2), input: JSON.stringify({ message: 'hello from workbench' }, null, 2) });
const selectedNodeId = ref('');
const selectedEdgeId = ref('');
const newNodeType = ref('API_REQUEST');
const nodeTypes = ['API_REQUEST', 'DATA_TRANSFORM', 'SET_VARIABLE', 'ASSERT', 'CONDITION', 'FOR_EACH'];
const selectedConfigText = ref('{}');
const parsedNodes = computed(() => {
  try {
    const value = JSON.parse(form.definition) as { nodes?: unknown };
    return Array.isArray(value.nodes) ? value.nodes.filter((node): node is Record<string, unknown> => Boolean(node) && typeof node === 'object') : [];
  } catch { return []; }
});
const graphError = computed(() => {
  try {
    const value = JSON.parse(form.definition) as { nodes?: unknown };
    return Array.isArray(value.nodes) ? '' : '流程定义需要包含 nodes 数组';
  } catch { return '流程定义 JSON 格式无效'; }
});
const graphNodes = computed<Node[]>(() => parsedNodes.value.map((node, index) => {
  const id = typeof node.id === 'string' ? node.id : `node-${index + 1}`;
  const latest = result.value?.nodes.find((item) => item.nodeId === id);
  const position = node.position && typeof node.position === 'object' ? node.position as { x?: number; y?: number } : {};
  return { id, type: 'default', position: { x: position.x ?? 100 + (index % 3) * 300, y: position.y ?? 40 + Math.floor(index / 3) * 180 }, data: { id, label: id, type: String(node.type || 'UNKNOWN'), status: String(latest?.status || 'idle').toLowerCase(), statusLabel: latest?.status || (latest ? '' : '等待执行') }, width: 240, height: 90 };
}));
const graphEdges = computed<Edge[]>(() => {
  try {
    const value = JSON.parse(form.definition) as { edges?: Edge[] };
    if (Array.isArray(value.edges)) return value.edges;
  } catch { return []; }
  return parsedNodes.value.slice(1).map((node, index) => ({ id: `legacy-${index}`, source: String(parsedNodes.value[index].id ?? `node-${index}`), target: String(node.id ?? `node-${index + 1}`), style: { stroke: '#94a3b8', strokeDasharray: '5 4' } }));
});
const selectedNode = computed(() => parsedNodes.value.find((node, index) => String(node.id ?? `node-${index + 1}`) === selectedNodeId.value));
const selectedNodeResult = computed(() => selectedNode.value ? nodeResult(String(selectedNode.value.id)) : undefined);

function setDefinition(value: Record<string, unknown>) { form.definition = JSON.stringify(value, null, 2); result.value = undefined; }
function readDefinition() { return JSON.parse(form.definition) as Record<string, unknown> & { nodes: Record<string, unknown>[]; edges?: Edge[] }; }
function defaultConfig(type: string) {
  if (type === 'API_REQUEST') return { sourceId: sources.value.find((source) => source.enabled)?.id ?? 0, method: 'GET', path: '/' };
  if (type === 'DATA_TRANSFORM') return { from: '${input.value}', assign: 'vars.result', operation: 'identity' };
  if (type === 'SET_VARIABLE') return { name: 'value', value: '${input.value}' };
  if (type === 'ASSERT') return { left: '${input.value}', operator: 'not_null' };
  if (type === 'CONDITION') return { left: '${input.enabled}', operator: 'eq', right: true };
  return { items: '${input.items}', assign: 'vars.items' };
}
function addNode() {
  try {
    const definition = readDefinition();
    const nodes = definition.nodes;
    const base = newNodeType.value.toLowerCase().replaceAll('_', '-');
    let suffix = nodes.length + 1;
    while (nodes.some((node) => node.id === `${base}-${suffix}`)) suffix += 1;
    nodes.push({ id: `${base}-${suffix}`, type: newNodeType.value, config: defaultConfig(newNodeType.value), position: { x: 100 + (nodes.length % 3) * 300, y: 40 + Math.floor(nodes.length / 3) * 180 } });
    setDefinition(definition);
  } catch (error) { showError(error); }
}
function connectNodes(connection: Connection) {
  if (!connection.source || !connection.target || connection.source === connection.target) return;
  try {
    const definition = readDefinition();
    const edges = Array.isArray(definition.edges) ? definition.edges : graphEdges.value.map((edge) => ({ ...edge, sourceHandle: definition.nodes.find((node) => node.id === edge.source)?.type === 'CONDITION' ? 'true' : undefined }));
    if (edges.some((edge) => edge.source === connection.source && edge.target === connection.target && edge.sourceHandle === (connection.sourceHandle ?? undefined))) return;
    const sourceNode = definition.nodes.find((node) => node.id === connection.source);
    if (sourceNode?.type === 'CONDITION' && !['true', 'false'].includes(connection.sourceHandle || '')) { showError(new Error('条件节点请选择 true 或 false 输出端口')); return; }
    const edge: Edge = { id: `edge-${crypto.randomUUID()}`, source: connection.source, target: connection.target, sourceHandle: connection.sourceHandle ?? undefined, targetHandle: connection.targetHandle ?? undefined };
    definition.edges = [...edges, edge];
    setDefinition(definition);
  } catch (error) { showError(error); }
}
function persistNodePosition(event: { node: Node }) {
  try {
    const definition = readDefinition();
    const node = definition.nodes.find((item) => item.id === event.node.id);
    if (node) { node.position = event.node.position; setDefinition(definition); }
  } catch (error) { showError(error); }
}
function selectGraphNode(event: { node: Node }) { selectedNodeId.value = event.node.id; }
function selectGraphEdge(event: { edge: Edge }) { selectedEdgeId.value = event.edge.id; }
function removeSelectedEdge() {
  if (!selectedEdgeId.value) return;
  const definition = readDefinition();
  definition.edges = graphEdges.value.filter((edge) => edge.id !== selectedEdgeId.value);
  selectedEdgeId.value = '';
  setDefinition(definition);
}
function removeSelectedNode() {
  if (!selectedNodeId.value) return;
  const definition = readDefinition();
  definition.nodes = definition.nodes.filter((node) => node.id !== selectedNodeId.value);
  if (Array.isArray(definition.edges)) definition.edges = definition.edges.filter((edge) => edge.source !== selectedNodeId.value && edge.target !== selectedNodeId.value);
  selectedNodeId.value = '';
  setDefinition(definition);
}
function applySelectedConfig() {
  if (!selectedNode.value) return;
  try {
    const config = JSON.parse(selectedConfigText.value) as unknown;
    if (!config || typeof config !== 'object' || Array.isArray(config)) throw new Error('节点配置必须是 JSON 对象');
    const definition = readDefinition();
    const node = definition.nodes.find((item) => item.id === selectedNodeId.value);
    if (node) { node.config = config; setDefinition(definition); }
  } catch (error) { showError(error); }
}

onMounted(async () => {
  try { project.value = await api.getProject(id); sources.value = await api.listSources(id); await loadFlows(); }
  catch (error) { showError(error); }
});


async function loadFlows() {
  flows.value = await api.listFlows(id);
  if (selected.value) selected.value = flows.value.find((flow) => flow.id === selected.value?.id);
}

function selectFlow(flow: ApiFlow) {
  selected.value = flow;
  selectedNodeId.value = '';
  selectedConfigText.value = '{}';
  form.name = flow.name;
  form.description = flow.description || '';
  try { form.definition = JSON.stringify(JSON.parse(flow.definitionJson), null, 2); }
  catch { form.definition = flow.definitionJson; }
  result.value = undefined;
  message.value = '';
  void loadRuns();
}

function newFlow() {
  selected.value = undefined;
  selectedNodeId.value = '';
  selectedConfigText.value = '{}';
  form.name = '';
  form.description = '';
  form.definition = JSON.stringify(emptyDefinition, null, 2);
  form.input = JSON.stringify({ message: 'hello from workbench' }, null, 2);
  result.value = undefined;
  runs.value = [];
  message.value = '';
}

function parseForm() {
  const name = form.name.trim();
  if (!name) throw new Error('请输入流程名称');
  return { name, description: form.description.trim(), definition: JSON.parse(form.definition) as unknown };
}

async function save() {
  try {
    const payload = parseForm();
    const flow = selected.value ? await api.updateFlow(id, selected.value.id, payload) : await api.createFlow(id, payload);
    await loadFlows();
    selectFlow(flows.value.find((item) => item.id === flow.id) || flow);
    ElMessage.success('流程已保存');
  } catch (error) { showError(error); }
}

async function validate() {
  if (!selected.value) { await save(); if (!selected.value) return; }
  validating.value = true;
  try {
    const flow = await api.updateFlow(id, selected.value.id, parseForm());
    selected.value = flow;
    const response = await api.validateFlow(Number(id), flow.id);
    messageType.value = response.valid ? 'success' : 'error';
    message.value = response.valid ? '流程定义校验通过' : response.errors.join('；');
  } catch (error) { showError(error); }
  finally { validating.value = false; }
}

async function saveAndRun() {
  running.value = true;
  try {
    let input: unknown;
    try { input = JSON.parse(form.input); } catch { throw new Error('运行输入不是有效 JSON'); }
    const payload = parseForm();
    const flow = selected.value ? await api.updateFlow(id, selected.value.id, payload) : await api.createFlow(id, payload);
    selected.value = flow;
    await loadFlows();
    const runResult = await api.runFlow(Number(id), flow.id, input);
    result.value = runResult;
    await loadRuns();
    messageType.value = runResult.run.status === 'PASSED' ? 'success' : 'error';
    message.value = runResult.run.error || `执行完成：${runResult.run.status}`;
  } catch (error) { showError(error); }
  finally { running.value = false; }
}

async function removeFlow() {
  if (!selected.value) return;
  try {
    await ElMessageBox.confirm(`确定删除流程“${selected.value.name}”及其运行历史吗？`, '删除流程', { type: 'warning' });
    await api.deleteFlow(id, selected.value.id);
    newFlow();
    await loadFlows();
  } catch (error) { if (error !== 'cancel' && error !== 'close') showError(error); }
}

async function loadRuns() {
  if (selected.value) runs.value = await api.listFlowRuns(Number(id), selected.value.id);
}

async function openRun(run: FlowRun) {
  try { result.value = await api.getFlowRun(Number(id), run.id); }
  catch (error) { showError(error); }
}

function prettyNode(node: Record<string, unknown>) { return JSON.stringify(node, null, 2); }
function nodeResult(nodeId: string): Record<string, unknown> | undefined { return result.value?.nodes.find((node) => node.nodeId === nodeId) as Record<string, unknown> | undefined; }
function showError(error: unknown) { messageType.value = 'error'; message.value = error instanceof Error ? error.message : String(error); }

// Keep the inspector editable when the graph selection changes.
import { watch } from 'vue';
watch(selectedNode, (node) => { selectedConfigText.value = JSON.stringify(node?.config ?? {}, null, 2); }, { immediate: true });
</script>

<style scoped>
.flow-page { min-height: 100vh; background: var(--bg-page); }
.flow-page.is-embedded { height: 100%; min-height: 0; overflow: auto; }
.flow-layout { display: grid; grid-template-columns: 280px minmax(0, 1fr); gap: 16px; padding: 0 28px 16px; align-items: start; }
.flow-list, .flow-editor, .history-panel { min-width: 0; }
.flow-list-item { width: 100%; display: grid; gap: 5px; padding: 13px 16px; text-align: left; color: var(--text-primary); border: 0; border-top: 1px solid var(--border-subtle); background: white; }
.flow-list-item:hover, .flow-list-item.active { background: var(--bg-selected); }
.flow-list-item span, .flow-list-item small { color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.flow-form { display: grid; gap: 12px; padding: 18px; }
.flow-form label { color: var(--text-secondary); font-weight: 600; }
.flow-form :deep(textarea) { font-family: var(--font-mono); }
.graph-heading, .node-inspector-heading { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.graph-heading div { display: grid; gap: 4px; }
.graph-heading span { color: var(--text-muted); font-size: 12px; }
.graph-error { color: var(--el-color-danger); font-size: 13px; }
.flow-graph { height: 360px; border: 1px solid var(--border-subtle); border-radius: 8px; overflow: hidden; }
.flow-node-card { position: relative; width: 100%; height: 100%; display: grid; gap: 3px; padding: 9px 12px; text-align: left; color: var(--text-primary); border: 1px solid #d8deea; border-left: 4px solid #94a3b8; border-radius: 8px; background: #fff; cursor: grab; }
.flow-node-card.is-passed { border-left-color: #22c55e; }
.flow-node-card.is-failed { border-left-color: #ef4444; }
.flow-node-card.is-skipped { border-left-color: #f59e0b; }
.flow-node-type, .flow-node-card small { color: var(--text-muted); font-size: 11px; }
.node-inspector { padding: 12px; border: 1px solid var(--border-subtle); border-radius: 8px; background: #fff; }
.node-inspector pre { max-height: 260px; margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; }
.condition-label { position: absolute; bottom: 1px; color: var(--text-muted); font-size: 10px; }
.condition-true { left: 28%; }
.condition-false { right: 28%; }
.condition-handle { bottom: -4px !important; }
.handle-true { left: 32% !important; }
.handle-false { left: 68% !important; }
.config-apply { margin-top: 8px; }
.run-result { padding: 0 18px 18px; }
.run-result pre { white-space: pre-wrap; overflow-wrap: anywhere; max-height: 320px; }
.history-panel { margin: 0 28px 24px; }
@media (max-width: 900px) { .flow-layout { grid-template-columns: 1fr; } }
</style>
