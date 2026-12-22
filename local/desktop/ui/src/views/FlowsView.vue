<template>
  <main class="flow-page" :class="{ 'is-embedded': embedded }">
    <header class="flow-topbar">
      <div class="flow-title-block">
        <div class="flow-title-icon"><Workflow :size="17" /></div>
        <div>
          <div class="flow-eyebrow">{{ project?.name || '项目' }} / 任务编排</div>
          <div class="flow-title-row"><h1>{{ form.name || '未命名路线' }}</h1><span class="flow-save-state" :class="{ 'is-saved': Boolean(selected) }"><CheckCircle2 :size="13" />{{ selected ? '已保存' : '草稿' }}</span></div>
        </div>
      </div>
      <div class="flow-top-actions">
        <el-button @click="save"><Save :size="15" />保存</el-button>
        <el-button @click="validate" :loading="validating"><CheckCircle2 :size="15" />校验</el-button>
        <el-button type="primary" :loading="running" @click="saveAndRun"><CirclePlay :size="15" />运行路线</el-button>
      </div>
    </header>

    <section class="flow-workbench">
      <aside class="flow-sidebar">
        <div class="flow-sidebar-header">
          <div><strong>路线</strong><span>{{ flows.length }}</span></div>
          <button type="button" class="icon-button" title="刷新路线" aria-label="刷新路线" @click="loadFlows"><RefreshCw :size="15" /></button>
        </div>
        <button type="button" class="new-flow-button" @click="openCreateRouteDialog"><Plus :size="16" />新建路线</button>
        <button type="button" class="knowledge-flow-button" :disabled="knowledgeFlowCreating" @click="createKnowledgeEditFlow"><Database :size="15" />{{ knowledgeFlowCreating ? '创建中…' : '知识库编辑业务流程' }}</button>
        <div class="flow-list">
          <div v-for="flow in flows" :key="flow.id" class="flow-list-item" :class="{ active: selected?.id === flow.id }" role="button" tabindex="0" @click="selectFlow(flow)" @keydown.enter="selectFlow(flow)">
            <span class="flow-list-item-icon"><Workflow :size="14" /></span>
            <span class="flow-list-item-copy"><strong>{{ flow.name }}</strong><small>{{ flow.description || '单路线 API 任务' }}</small></span>
            <button type="button" class="flow-list-edit" title="修改路线信息" :aria-label="`修改路线 ${flow.name}`" @click.stop="editFlow(flow)"><Pencil :size="13" /></button>
            <button type="button" class="flow-list-delete" title="删除路线" :aria-label="`删除路线 ${flow.name}`" @click.stop="removeFlow(flow)"><Trash2 :size="13" /></button>
            <ChevronRight :size="14" class="flow-list-chevron" />
          </div>
          <div v-if="!flows.length" class="flow-list-empty"><Layers3 :size="20" /><span>还没有任务路线</span><small>新建一条路线开始编排</small></div>
        </div>
        <div class="flow-sidebar-bottom">
          <div class="memory-summary">
            <div class="memory-summary-icon"><Database :size="15" /></div>
            <div><strong>工作区记忆</strong><span>{{ Object.keys(workspaceVariables).length }} 个变量可复用</span></div>
            <span class="status-dot" :class="workspaceMemory ? 'is-ready' : 'is-muted'" />
          </div>
          <button v-if="selected" type="button" class="sidebar-link" @click="clearWorkspaceVariables"><Trash2 :size="13" />清空记忆变量</button>
        </div>
      </aside>

      <section class="flow-stage">
        <div class="flow-stage-toolbar">
          <div class="mode-switch" role="tablist" aria-label="编排模式">
            <button type="button" class="active" role="tab" aria-selected="true"><Workflow :size="14" />接口流程</button>
          </div>
          <div class="stage-toolbar-actions">
            <label class="memory-toggle"><el-checkbox v-model="workspaceMemory" />记住工作区变量</label>
            <button type="button" class="text-action" @click="openCreateRouteDialog"><FilePlus2 :size="14" />新建</button>
            <button v-if="selected" type="button" class="text-action danger" @click="removeFlow()"><Trash2 :size="14" />删除</button>
          </div>
        </div>

        <div v-if="message" class="flow-message" :class="`is-${messageType}`"><CircleAlert :size="15" />{{ message }}</div>

        <div class="flow-editor-layout">
          <section class="flow-canvas-panel">
            <div class="canvas-header">
              <div class="canvas-heading"><div class="canvas-title-line"><h2>接口流程</h2><el-popover placement="bottom-start" trigger="click" width="280"><template #reference><button type="button" class="canvas-help-button" title="查看编排说明" aria-label="查看编排说明"><CircleHelp :size="14" /></button></template><div class="canvas-help-popover"><strong>编排说明</strong><span>拖拽卡片调整位置，从卡片端口拖出连线建立节点关联。悬停连线可删除，卡片下方的加号可插入新节点。</span></div></el-popover></div></div>
              <div class="canvas-actions">
                <div class="sequence-zoom-controls" role="group" aria-label="接口流程缩放">
                  <button type="button" title="缩小接口流程" aria-label="缩小接口流程" :disabled="flowZoom <= flowZoomMin" @click="zoomGraph(-1)"><Minus :size="13" /></button>
                  <button type="button" class="sequence-zoom-value" title="重新定位接口流程" @click="fitGraphToContent(true)">{{ flowZoomLabel }}</button>
                  <button type="button" title="放大接口流程" aria-label="放大接口流程" :disabled="flowZoom >= flowZoomMax" @click="zoomGraph(1)"><Plus :size="13" /></button>
                </div>
              </div>
            </div>

            <div v-if="graphError" class="graph-error"><CircleAlert :size="15" />{{ graphError }}</div>
            <div class="flow-graph-canvas">
              <VueFlow :nodes="graphNodes" :edges="graphEdges" :edge-types="edgeTypes" :nodes-draggable="true" :nodes-connectable="true" :elements-selectable="true" snap-to-grid :snap-grid="[15, 15]" :min-zoom="flowZoomMin" :max-zoom="flowZoomMax" :default-edge-options="{ type: 'button' }" @init="handleFlowInit" @nodes-initialized="handleNodesInitialized" @viewport-change="handleViewportChange" @connect="connectNodes" @node-drag-stop="persistNodePosition" @node-click="selectGraphNode" @edge-click="selectGraphEdge" @edge-double-click="removeGraphEdge">
                <template #node-api="{ data }">
                  <div class="flow-node-card api-flow-node" :class="[`is-${data.status || 'idle'}`, { selected: selectedNodeId === data.id } ]" tabindex="0" @click.stop="selectedNodeId = data.id" @focusin.stop="selectedNodeId = data.id">
                    <!-- Keep a connection anchor on each edge of the card. Vue Flow will use the
                         nearest source/target pair when a user draws a connection, while the
                         bottom anchor remains the FastGPT-style “add next node” affordance. -->
                    <Handle id="target-top" type="target" :position="Position.Top" class="api-flow-handle api-connection-target" />
                    <Handle id="target-right" type="target" :position="Position.Right" class="api-flow-handle api-connection-target" />
                    <!-- Keep an explicit id on every side. Vue Flow otherwise treats an
                         undefined handle id as the first source/target handle, which can
                         make a downward connection unexpectedly jump to the top anchor. -->
                    <Handle id="target-bottom" type="target" :position="Position.Bottom" class="api-flow-handle api-connection-target api-connection-target-bottom" />
                    <Handle id="target-left" type="target" :position="Position.Left" class="api-flow-handle api-connection-target" />
                    <Handle id="source-top" type="source" :position="Position.Top" class="api-flow-handle api-connection-source" />
                    <Handle id="source-right" type="source" :position="Position.Right" class="api-flow-handle api-connection-source" />
                    <Handle id="source-left" type="source" :position="Position.Left" class="api-flow-handle api-connection-source" />
                    <div class="api-task-card-shell">
                      <div class="api-task-floating-actions nodrag" @click.stop>
                        <button type="button" title="折叠卡片" @click="toggleNodeCollapsed(data.id)"><ChevronDown :size="14" :class="{ rotated: collapsedNodeIds.has(data.id) }" /><span>{{ collapsedNodeIds.has(data.id) ? '展开' : '折叠' }}</span></button>
                        <button type="button" title="调试此路线" @click="debugNode(data.id)"><CirclePlay :size="14" /><span>调试</span></button>
                        <button type="button" title="复制接口卡片" @click="duplicateNode(data.id)"><Copy :size="14" /><span>复制</span></button>
                        <button type="button" title="删除接口卡片" @click="selectedNodeId = data.id; removeSelectedNode()"><Trash2 :size="14" /><span>删除</span></button>
                      </div>
                      <div class="api-task-card" :class="{ collapsed: collapsedNodeIds.has(data.id) }">
                        <div class="api-task-card-header"><div class="api-task-card-title" @click.stop="beginApiEdit(data.id)"><span class="api-task-icon"><Workflow :size="16" /></span><div><div class="api-card-title-row"><strong>接口任务 #{{ apiNodeIndex(data.id) }}</strong><el-tooltip v-if="apiEditingNodeId !== data.id" content="点击标题选择或编辑 API" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip><button v-if="apiEditingNodeId !== data.id" type="button" class="api-schema-button nodrag" title="从接口文档导入入参和出参" aria-label="从接口文档导入入参和出参" @click.stop="openApiSchemaPicker(data.id)"><Braces :size="13" /></button></div><el-select v-if="apiEditingNodeId === data.id" class="api-card-operation-select nodrag" filterable fit-input-width teleported append-to="body" placement="bottom-start" popper-class="api-operation-popper" :model-value="apiNodeOperationValue(data.id)" placeholder="选择接口" @click.stop @update:model-value="chooseApiOperationForNode(data.id, $event)"><el-option v-for="operation in operations" :key="`${operation.sourceId}-${operation.method}-${operation.path}`" :label="`${operation.method} ${operation.path}${operation.summary ? ' · ' + operation.summary : ''}`" :value="`${operation.sourceId}|${operation.method}|${operation.path}`" /></el-select><button v-if="apiEditingNodeId !== data.id" type="button" class="api-card-operation-summary nodrag" @click.stop="beginApiEdit(data.id)"><span class="api-method">{{ apiNodeConfig(data.id).method || 'GET' }}</span><span>{{ apiNodeConfig(data.id).path || '/' }}</span><small>{{ apiNodeConfig(data.id).sourceId ? `来源 #${apiNodeConfig(data.id).sourceId}` : '选择接口' }}</small></button></div></div><span class="node-status-dot" :class="`is-${data.status || 'idle'}`" /></div>
                        <div v-if="!collapsedNodeIds.has(data.id)" class="api-task-card-body nodrag">
                          <section class="api-task-card-section"><div class="api-task-card-section-title"><span class="api-task-rule" />输入 <el-tooltip content="可以引用工作区变量，也可以填写固定值" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip><button type="button" class="api-card-add-button" @click.stop="addApiCardInput(data.id)"><Plus :size="12" />添加</button></div><div class="api-card-input-head"><span>变量名</span><span>取值方式</span><span>值 / 引用变量</span><span>位置</span><span aria-hidden="true" /><span aria-hidden="true" /></div><div v-for="(item, inputIndex) in apiNodeInputs(data.id)" :key="`graph-api-input-${data.id}-${inputIndex}`" class="api-card-input-edit-row"><el-input :model-value="String(item.name || '')" placeholder="参数名" @click.stop @update:model-value="updateApiCardArray(data.id, 'inputs', inputIndex, 'name', $event)" /><el-select :model-value="String(item.mode || 'reference')" @click.stop @update:model-value="updateApiCardArray(data.id, 'inputs', inputIndex, 'mode', $event)"><el-option label="工作区变量" value="reference" /><el-option label="固定值" value="fixed" /></el-select><el-input v-if="item.mode !== 'fixed'" :model-value="String(item.reference || '')" placeholder="${vars.value}" @click.stop @update:model-value="updateApiCardArray(data.id, 'inputs', inputIndex, 'reference', $event)" /><el-input v-else :model-value="String(item.value ?? '')" placeholder="固定值" @click.stop @update:model-value="updateApiCardArray(data.id, 'inputs', inputIndex, 'value', $event)" /><el-select :model-value="String(item.location || 'query')" @click.stop @update:model-value="updateApiCardArray(data.id, 'inputs', inputIndex, 'location', $event)"><el-option label="Query" value="query" /><el-option label="Path" value="path" /><el-option label="Header" value="header" /><el-option label="Body" value="body" /></el-select><button v-if="item.mode !== 'fixed'" type="button" class="api-card-unlink-button" title="解除变量关联" @click.stop="clearApiCardInputReference(data.id, inputIndex)">×</button><span v-else class="api-card-unlink-placeholder" aria-hidden="true" /><button type="button" class="api-card-remove-button" title="删除入参" @click.stop="removeApiCardInput(data.id, inputIndex)"><Trash2 :size="14" /></button></div><div v-if="!apiNodeInputs(data.id).length" class="api-task-card-empty">暂无入参</div></section>
                          <section class="api-task-card-section"><div class="api-task-card-section-title"><span class="api-task-rule" />输出 <el-tooltip content="路径从执行结果根开始：body 是接口响应体；$ 是完整 HTTP 响应（含 status、headers）。知识库分页接口的 body.data.data 分别是响应体、统一返回 data 和分页 data 数组。" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip><button v-if="nodeResult(data.id)" type="button" class="api-card-add-button api-response-picker-button" title="展开最近一次完整响应并选择字段" @click.stop="openResponseJsonPicker(data.id)"><Braces :size="12" />响应示例</button><button type="button" class="api-card-add-button" @click.stop="addApiCardOutput(data.id)"><Plus :size="12" />添加</button></div><div class="api-card-output-head"><span>变量名</span><span>提取路径</span><span>工作区变量</span><span aria-hidden="true" /><span aria-hidden="true" /></div><div v-for="(item, outputIndex) in apiNodeOutputs(data.id)" :key="`graph-api-output-${data.id}-${outputIndex}`" class="api-card-output-edit-row"><el-input :model-value="String(item.name || '')" placeholder="变量名" @click.stop @update:model-value="updateApiCardArray(data.id, 'outputs', outputIndex, 'name', $event)" /><el-input :model-value="String(item.path || '')" placeholder="body.data.id" title="使用 body 读取业务响应体，使用 $ 读取完整 HTTP 回包根对象" @click.stop @update:model-value="updateApiCardArray(data.id, 'outputs', outputIndex, 'path', $event)" /><el-input :model-value="apiCardOutputVariable(item)" placeholder="例如 selectedId" @click.stop @update:model-value="updateApiCardOutputVariable(data.id, outputIndex, $event)" /><button type="button" class="api-card-unlink-button" title="解除工作区关联" @click.stop="clearApiCardOutputAssignment(data.id, outputIndex)">×</button><button type="button" class="api-card-remove-button" title="删除出参" @click.stop="removeApiCardOutput(data.id, outputIndex)"><Trash2 :size="14" /></button></div><div v-if="!apiNodeOutputs(data.id).length" class="api-task-card-empty">暂无出参</div></section>
                          <details class="api-hook-editor"><summary><span class="api-task-rule" />前置操作 <code>before(request, vars)</code></summary><HookEditor class="api-hook-textarea" :model-value="String(apiNodeConfig(data.id).beforeCode || defaultBeforeCode)" :variables="apiHookVariableNames(data.id)" @click.stop @update:model-value="updateApiCardConfig(data.id, 'beforeCode', $event)" /></details>
                          <details class="api-hook-editor"><summary><span class="api-task-rule" />后置操作 <code>after(response, vars)</code></summary><HookEditor class="api-hook-textarea" :model-value="String(apiNodeConfig(data.id).afterCode || defaultAfterCode)" :variables="apiHookVariableNames(data.id)" @click.stop @update:model-value="updateApiCardConfig(data.id, 'afterCode', $event)" /></details>
                          <div class="api-task-response"><span>完整响应数据</span><code>Object</code><el-tooltip content="出参会同步写入工作区变量" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip></div>
                        </div>
                      </div>
                    </div>
                    <Handle id="source-bottom" type="source" :position="Position.Bottom" class="graph-source-add-handle api-connection-source-bottom" aria-label="拖拽建立连线，点击新增接口任务" @click.stop="openNodeInsertAfterNode(data.id)" />
                  </div>
                </template>
              </VueFlow>
              <button v-if="!graphNodes.length" type="button" class="graph-add-root nodrag" @click="insertNodeAt(0)"><Plus :size="15" />添加接口任务</button>
            </div>
            <div v-if="false" ref="sequenceCanvasRef" class="sequence-canvas" :class="{ 'is-panning': sequencePanning }" @pointerdown="startSequencePan" @pointermove="moveSequencePan" @pointerup="endSequencePan" @pointercancel="endSequencePan" @pointerleave="endSequencePan" @wheel="handleSequenceWheel">
              <div class="sequence-canvas-content" :style="sequenceCanvasContentStyle">
                <div class="route-start"><span class="route-marker"><Zap :size="13" /></span><span>开始</span></div>
                <div class="sequence-breakpoint"><div class="sequence-connector" /><div class="sequence-link-actions"><button type="button" class="sequence-insert-button" title="在路线开头添加节点" aria-label="在路线开头添加节点" @click.stop="insertNodeAt(0)"><Plus :size="13" /></button></div></div>
                <template v-for="(node, index) in graphNodes" :key="node.id">
                  <article class="sequence-step" :class="[`is-${node.data.status || 'idle'}`, { selected: selectedNodeId === node.id }, { 'is-api-request': node.data.type === 'API_REQUEST' }, { 'is-code-run': node.data.type === 'CODE_RUN' }]" draggable="true" @dragstart="draggingNodeId = node.id" @dragover.prevent @drop.prevent="dropNode(node.id)" @click="selectedNodeId = node.id">
                    <template v-if="node.data.type === 'API_REQUEST'">
                      <div class="api-task-card-shell">
                        <div class="api-task-floating-actions nodrag" @click.stop>
                          <button type="button" title="折叠卡片" @click="toggleNodeCollapsed(node.id)"><ChevronDown :size="14" :class="{ rotated: collapsedNodeIds.has(node.id) }" /><span>{{ collapsedNodeIds.has(node.id) ? '展开' : '折叠' }}</span></button>
                          <button type="button" title="调试此路线" @click="debugNode(node.id)"><CirclePlay :size="14" /><span>调试</span></button>
                          <button type="button" title="复制接口卡片" @click="duplicateNode(node.id)"><Copy :size="14" /><span>复制</span></button>
                          <button type="button" title="删除接口卡片" @click="selectedNodeId = node.id; removeSelectedNode()"><Trash2 :size="14" /><span>删除</span></button>
                        </div>
                        <div class="api-task-card" :class="{ collapsed: collapsedNodeIds.has(node.id) }">
                          <div class="api-task-card-header">
                            <div class="api-task-card-title" @click.stop="beginApiEdit(node.id)"><span class="api-task-icon"><Workflow :size="16" /></span><div><div class="api-card-title-row"><strong>接口任务 #{{ index + 1 }}</strong><el-tooltip v-if="apiEditingNodeId !== node.id" content="点击标题选择或编辑 API" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip><button v-if="apiEditingNodeId !== node.id" type="button" class="api-schema-button nodrag" title="从接口文档导入入参和出参" aria-label="从接口文档导入入参和出参" @click.stop="openApiSchemaPicker(node.id)"><Braces :size="13" /></button></div><el-select v-if="apiEditingNodeId === node.id" class="api-card-operation-select nodrag" filterable fit-input-width teleported append-to="body" placement="bottom-start" popper-class="api-operation-popper" :model-value="apiNodeOperationValue(node.id)" placeholder="选择接口" @click.stop @update:model-value="chooseApiOperationForNode(node.id, $event)"><el-option v-for="operation in operations" :key="`${operation.sourceId}-${operation.method}-${operation.path}`" :label="`${operation.method} ${operation.path}${operation.summary ? ' · ' + operation.summary : ''}`" :value="`${operation.sourceId}|${operation.method}|${operation.path}`" /></el-select><button v-if="apiEditingNodeId !== node.id" type="button" class="api-card-operation-summary nodrag" @click.stop="beginApiEdit(node.id)"><span class="api-method">{{ apiNodeConfig(node.id).method || 'GET' }}</span><span>{{ apiNodeConfig(node.id).path || '/' }}</span><small>{{ apiNodeConfig(node.id).sourceId ? `来源 #${apiNodeConfig(node.id).sourceId}` : '选择接口' }}</small></button></div></div>
                          </div>
                          <div v-if="!collapsedNodeIds.has(node.id)" class="api-task-card-body nodrag">
                          <section class="api-task-card-section"><div class="api-task-card-section-title"><span class="api-task-rule" />输入 <el-tooltip content="可以引用工作区变量，也可以填写固定值" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip><button type="button" class="api-card-add-button" @click.stop="addApiCardInput(node.id)"><Plus :size="12" />添加</button></div><div class="api-card-input-head"><span>变量名</span><span>取值方式</span><span>值 / 引用变量</span><span>位置</span><span aria-hidden="true" /><span aria-hidden="true" /></div><div v-for="(item, inputIndex) in apiNodeInputs(node.id)" :key="`canvas-api-input-${node.id}-${inputIndex}`" class="api-card-input-edit-row"><el-input :model-value="String(item.name || '')" placeholder="参数名" @click.stop @update:model-value="updateApiCardArray(node.id, 'inputs', inputIndex, 'name', $event)" /><el-select :model-value="String(item.mode || 'reference')" @click.stop @update:model-value="updateApiCardArray(node.id, 'inputs', inputIndex, 'mode', $event)"><el-option label="工作区变量" value="reference" /><el-option label="固定值" value="fixed" /></el-select><el-input v-if="item.mode !== 'fixed'" :model-value="String(item.reference || '')" placeholder="${vars.value}" @click.stop @update:model-value="updateApiCardArray(node.id, 'inputs', inputIndex, 'reference', $event)" /><el-input v-else :model-value="String(item.value ?? '')" placeholder="固定值" @click.stop @update:model-value="updateApiCardArray(node.id, 'inputs', inputIndex, 'value', $event)" /><el-select :model-value="String(item.location || 'query')" @click.stop @update:model-value="updateApiCardArray(node.id, 'inputs', inputIndex, 'location', $event)"><el-option label="Query" value="query" /><el-option label="Path" value="path" /><el-option label="Header" value="header" /><el-option label="Body" value="body" /></el-select><button v-if="item.mode !== 'fixed'" type="button" class="api-card-unlink-button" title="解除变量关联" @click.stop="clearApiCardInputReference(node.id, inputIndex)">×</button><span v-else class="api-card-unlink-placeholder" aria-hidden="true" /><button type="button" class="api-card-remove-button" title="删除入参" @click.stop="removeApiCardInput(node.id, inputIndex)"><Trash2 :size="14" /></button></div><div v-if="!apiNodeInputs(node.id).length" class="api-task-card-empty">暂无入参</div></section>
                          <section class="api-task-card-section"><div class="api-task-card-section-title"><span class="api-task-rule" />输出 <el-tooltip content="路径从执行结果根开始：body 是接口响应体；$ 是完整 HTTP 响应（含 status、headers）。知识库分页接口的 body.data.data 分别是响应体、统一返回 data 和分页 data 数组。" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip><button v-if="nodeResult(node.id)" type="button" class="api-card-add-button api-response-picker-button" title="展开最近一次完整响应并选择字段" @click.stop="openResponseJsonPicker(node.id)"><Braces :size="12" />响应示例</button><button type="button" class="api-card-add-button" @click.stop="addApiCardOutput(node.id)"><Plus :size="12" />添加</button></div><div class="api-card-output-head"><span>变量名</span><span>提取路径</span><span>工作区变量</span><span aria-hidden="true" /><span aria-hidden="true" /></div><div v-for="(item, outputIndex) in apiNodeOutputs(node.id)" :key="`canvas-api-output-${node.id}-${outputIndex}`" class="api-card-output-edit-row"><el-input :model-value="String(item.name || '')" placeholder="变量名" @click.stop @update:model-value="updateApiCardArray(node.id, 'outputs', outputIndex, 'name', $event)" /><el-input :model-value="String(item.path || '')" placeholder="body.data.id" title="使用 body 读取业务响应体，使用 $ 读取完整 HTTP 回包根对象" @click.stop @update:model-value="updateApiCardArray(node.id, 'outputs', outputIndex, 'path', $event)" /><el-input :model-value="apiCardOutputVariable(item)" placeholder="例如 selectedId" @click.stop @update:model-value="updateApiCardOutputVariable(node.id, outputIndex, $event)" /><button type="button" class="api-card-unlink-button" title="解除工作区关联" @click.stop="clearApiCardOutputAssignment(node.id, outputIndex)">×</button><button type="button" class="api-card-remove-button" title="删除出参" @click.stop="removeApiCardOutput(node.id, outputIndex)"><Trash2 :size="14" /></button></div><div v-if="!apiNodeOutputs(node.id).length" class="api-task-card-empty">暂无出参</div></section>
                          <details class="api-hook-editor"><summary><span class="api-task-rule" />前置操作 <code>before(request, vars)</code></summary><HookEditor class="api-hook-textarea" :model-value="String(apiNodeConfig(node.id).beforeCode || defaultBeforeCode)" :variables="apiHookVariableNames(node.id)" @click.stop @update:model-value="updateApiCardConfig(node.id, 'beforeCode', $event)" /></details>
                          <details class="api-hook-editor"><summary><span class="api-task-rule" />后置操作 <code>after(response, vars)</code></summary><HookEditor class="api-hook-textarea" :model-value="String(apiNodeConfig(node.id).afterCode || defaultAfterCode)" :variables="apiHookVariableNames(node.id)" @click.stop @update:model-value="updateApiCardConfig(node.id, 'afterCode', $event)" /></details>
                          <div class="api-task-response"><span>完整响应数据</span><code>Object</code><el-tooltip content="出参会同步写入工作区变量" placement="top"><CircleHelp :size="13" class="api-card-help" /></el-tooltip></div>
                        </div>
                      </div>
                      </div>
                    </template>
                    <template v-else-if="node.data.type === 'CODE_RUN'">
                      <div class="code-run-card">
                        <div class="code-run-card-header"><div class="code-run-card-title"><span class="code-run-icon"><Code2 :size="16" /></span><div><strong>代码运行 #{{ index + 1 }}</strong><small>执行一段简单的脚本代码，通常用于进行复杂的数据处理。</small></div></div><div class="code-run-card-menu"><span class="node-status-dot" :class="`is-${node.data.status || 'idle'}`" /><button type="button" title="折叠代码卡片" @click.stop="selectedNodeId = node.id">⌃</button><button type="button" title="复制节点" @click.stop="duplicateNode(node.id)">⧉</button></div></div>
                        <section class="code-run-card-section"><div class="code-run-card-section-title"><span class="code-run-rule" />输入 <small>自定义变量</small></div><div class="code-run-input-head"><span>变量名</span><span>引用变量</span><span>数据类型</span><span aria-hidden="true" /></div><div v-for="(item, inputIndex) in codeNodeInputs(node.id)" :key="`canvas-input-${node.id}-${inputIndex}`" class="code-run-input-row"><span>{{ String(item.name || '变量') }}</span><span class="code-run-reference">{{ String(item.reference || '未设置') }}</span><span class="code-run-type">{{ String(item.type || 'Any') }}</span><button type="button" class="code-remove-button" title="删除入参" @click.stop="removeCodeNodeInput(node.id, inputIndex)"><Trash2 :size="14" /></button></div><div v-if="!codeNodeInputs(node.id).length" class="code-run-card-empty">脚本没有声明输入参数</div></section>
                        <section class="code-run-script"><div class="code-run-script-toolbar"><span>JavaScript</span><small>本地安全运行时</small><button type="button" @click.stop="selectedNodeId = node.id">编辑脚本</button></div><pre>{{ codeNodeConfig(node.id).code || defaultCodeTemplate }}</pre></section>
                        <section class="code-run-card-section code-run-output-section"><div class="code-run-card-section-title"><span class="code-run-rule" />输出 <small>脚本出参处理</small></div><div class="code-run-output-head"><span>变量名</span><span>数据类型</span><span aria-hidden="true" /></div><div v-for="(item, outputIndex) in codeNodeOutputs(node.id)" :key="`canvas-output-${node.id}-${outputIndex}`" class="code-run-output-row"><span>{{ String(item.name || '变量') }}</span><span class="code-run-type">{{ String(item.type || 'Any') }}</span><button type="button" class="code-remove-button" title="删除出参" @click.stop="removeCodeNodeOutput(node.id, outputIndex)"><Trash2 :size="14" /></button></div><div v-if="!codeNodeOutputs(node.id).length" class="code-run-card-empty">保留脚本返回对象的全部字段</div><div class="code-run-catch"><span>报错捕获</span><span class="code-run-switch" :class="{ active: Boolean(codeNodeConfig(node.id).catchError) }" /><small>{{ codeNodeConfig(node.id).catchError ? '已开启' : '关闭' }}</small></div></section>
                        <div class="code-run-response"><span>完整响应数据</span><code>Object</code></div>
                      </div>
                    </template>
                    <template v-else>
                      <div class="step-drag"><GripVertical :size="16" /></div>
                      <span class="step-index">{{ index + 1 }}</span>
                      <div class="step-main"><div class="step-title-row"><strong>{{ node.data.label }}</strong><span class="node-type-pill">{{ nodeTypeLabels[node.data.type] || node.data.type }}</span></div><p>{{ nodeSummary(node) }}</p><small><span class="node-status-dot" :class="`is-${node.data.status || 'idle'}`" />{{ node.data.statusLabel }}</small></div>
                    </template>
                    <div class="step-actions"><button type="button" title="上移" aria-label="上移节点" :disabled="index === 0" @click.stop="moveNode(index, -1)">↑</button><button type="button" title="下移" aria-label="下移节点" :disabled="index === graphNodes.length - 1" @click.stop="moveNode(index, 1)">↓</button><button type="button" title="删除" aria-label="删除节点" @click.stop="selectedNodeId = node.id; removeSelectedNode()"><Trash2 :size="14" /></button></div>
                  </article>
                  <div class="sequence-breakpoint"><div class="sequence-connector" /><div class="sequence-link-actions"><button type="button" class="sequence-insert-button" :title="`在第 ${index + 1} 个节点后添加节点`" :aria-label="`在第 ${index + 1} 个节点后添加节点`" @click.stop="insertNodeAt(index + 1)"><Plus :size="13" /></button><button v-if="index < graphNodes.length - 1" type="button" class="sequence-unlink-button" title="解除下一节点关联" aria-label="解除下一节点关联" @click.stop="unlinkSequenceRelation(index)">×</button></div></div>
                </template>
                <div v-if="!graphNodes.length" class="sequence-empty"><Workflow :size="28" /><strong>从第一步开始搭建路线</strong><span>点击上方断点加号选择第一个节点</span></div>
                <div class="route-end"><span class="route-marker is-end"><CheckCircle2 :size="13" /></span><span>完成</span></div>
              </div>
            </div>

            <div class="canvas-footnote"><span><Info :size="14" />空白区域可拖动，滚轮可缩放 · 变量可使用 <code>${{ '{' }}vars.name{{ '}' }}</code>，节点结果可使用 <code>${{ '{' }}nodes.node-id.result{{ '}' }}</code></span><button type="button" class="text-action" @click="form.definition = JSON.stringify(JSON.parse(form.definition), null, 2)"><Code2 :size="14" />格式化定义</button></div>
          </section>

          <aside v-if="selected || graphNodes.length" class="flow-rail">
            <section class="rail-card rail-input-card">
              <div class="rail-card-header"><div><span class="rail-kicker">RUN INPUT</span><h3>本次运行入参</h3></div><button type="button" class="icon-button" title="格式化 JSON" aria-label="格式化运行入参" @click="formatInput"><Braces :size="15" /></button></div>
              <p class="rail-help">路线启动时传入，后续节点可用 <code>${{ '{' }}input.xxx{{ '}' }}</code> 引用。</p>
              <el-input v-model="form.input" type="textarea" class="rail-json-input" :rows="8" spellcheck="false" aria-label="本次运行入参 JSON" />
              <div class="rail-actions"><button type="button" class="run-button" :disabled="running" @click="saveAndRun"><CirclePlay :size="15" />{{ running ? '运行中…' : '运行路线' }}</button></div>
            </section>
            <section class="rail-card rail-output-card">
              <div class="rail-card-header"><div><span class="rail-kicker">LATEST OUTPUT</span><h3>最近一次输出</h3></div><el-tag v-if="result" :type="result.run.status === 'PASSED' ? 'success' : 'danger'" effect="plain">{{ result.run.status }}</el-tag></div>
              <div v-if="result?.run.error" class="rail-error"><CircleAlert :size="14" />{{ result.run.error }}</div>
              <pre v-if="latestOutput" class="rail-json-output">{{ prettyNode(latestOutput) }}</pre><div v-else class="rail-empty"><Braces :size="24" /><span>运行后将在这里显示节点输出</span></div>
            </section>
            <section class="rail-card rail-memory-card">
              <div class="rail-card-header"><div><span class="rail-kicker">WORKSPACE DEBUG</span><h3>工作区变量监控</h3></div><button type="button" class="icon-button" title="刷新工作区变量" aria-label="刷新工作区变量" @click="loadWorkspaceVariables"><RefreshCw :size="14" /></button></div>
              <p class="rail-help">实时查看接口卡片写入的工作区变量；卡片内填写变量名时不必输入 <code>vars.</code> 前缀，系统会自动归一化。</p>
              <div v-if="workspaceVariableEntries.length" class="workspace-variable-list">
                <div v-for="entry in workspaceVariableEntries" :key="entry[0]" class="workspace-variable-item">
                  <div class="workspace-variable-name"><code>vars.{{ entry[0] }}</code><span>{{ workspaceValueType(entry[1]) }}</span></div>
                  <pre>{{ prettyValue(entry[1]) }}</pre>
                </div>
              </div>
              <div v-else class="rail-empty workspace-variable-empty"><Braces :size="22" /><span>运行后将在这里显示工作区变量</span></div>
            </section>
            <details v-if="selected" class="rail-card rail-history-card" :open="runs.length > 0">
              <summary><span><RefreshCw :size="14" />历史执行记录 <em>{{ runs.length }}</em></span><button type="button" class="icon-button" title="刷新执行记录" aria-label="刷新执行记录" @click.stop="loadRuns"><RefreshCw :size="13" /></button></summary>
              <div v-if="runs.length" class="rail-history-table">
                <el-table :data="runs" stripe size="small" max-height="190" @row-click="openRun"><el-table-column prop="id" label="运行 ID" width="82" /><el-table-column prop="status" label="状态" width="74" /><el-table-column prop="startedAt" label="开始时间" min-width="130" /><el-table-column prop="error" label="错误" min-width="130" show-overflow-tooltip /></el-table>
              </div>
              <div v-else class="rail-history-empty">暂无执行记录</div>
            </details>

          </aside>
        </div>

        <el-dialog v-model="apiSchemaDialogVisible" title="从接口文档导入参数" width="760px" :close-on-click-modal="false" append-to-body>
          <div v-if="apiSchemaOperation" class="api-schema-dialog">
            <div class="api-schema-dialog-source"><Braces :size="17" /><strong>{{ apiSchemaOperation.method }} {{ apiSchemaOperation.path }}</strong><span>{{ apiSchemaOperation.sourceName }}<template v-if="apiSchemaOperation.operationId"> · {{ apiSchemaOperation.operationId }}</template></span></div>
            <div class="api-schema-dialog-toolbar"><span>从已加载的 OpenAPI 文档中批量选择字段，确认后写入当前卡片。</span><div><button type="button" @click="selectAllApiSchema('inputs')">全选入参</button><button type="button" @click="selectAllApiSchema('outputs')">全选出参</button><button type="button" @click="clearApiSchemaSelection">清空</button></div></div>
            <div class="api-schema-dialog-grid">
              <section class="api-schema-dialog-section"><div class="api-schema-dialog-section-head"><strong>请求入参</strong><span>{{ apiSchemaSelectedInputs.length }}/{{ apiSchemaInputCandidates.length }}</span></div><div v-if="apiSchemaInputCandidates.length" class="api-schema-candidate-list"><label v-for="candidate in apiSchemaInputCandidates" :key="candidate.key" class="api-schema-candidate"><input v-model="apiSchemaSelectedInputs" type="checkbox" :value="candidate.key" /><span class="api-schema-candidate-main"><strong>{{ candidate.name }}</strong><small>{{ candidate.location }} · {{ candidate.type }}<template v-if="candidate.required"> · 必填</template></small><em v-if="candidate.description">{{ candidate.description }}</em></span><code>{{ candidate.path }}</code></label></div><div v-else class="api-schema-dialog-empty">当前文档没有可识别的请求参数</div></section>
              <section class="api-schema-dialog-section"><div class="api-schema-dialog-section-head"><strong>响应出参</strong><span>{{ apiSchemaSelectedOutputs.length }}/{{ apiSchemaOutputCandidates.length }}</span></div><div v-if="apiSchemaOutputCandidates.length" class="api-schema-candidate-list"><label v-for="candidate in apiSchemaOutputCandidates" :key="candidate.key" class="api-schema-candidate"><input v-model="apiSchemaSelectedOutputs" type="checkbox" :value="candidate.key" /><span class="api-schema-candidate-main"><strong>{{ candidate.name }}</strong><small>{{ candidate.type }}<template v-if="candidate.required"> · 必填</template></small><em v-if="candidate.description">{{ candidate.description }}</em></span><code>{{ candidate.path }}</code></label></div><div v-else class="api-schema-dialog-empty">当前文档没有可识别的响应字段</div></section>
            </div>
          </div>
          <template #footer><el-button @click="apiSchemaDialogVisible = false">取消</el-button><el-button type="primary" :disabled="!apiSchemaSelectedInputs.length && !apiSchemaSelectedOutputs.length" @click="importSelectedApiSchema">导入已选参数（{{ apiSchemaSelectedInputs.length + apiSchemaSelectedOutputs.length }}）</el-button></template>
        </el-dialog>

        <el-dialog v-model="responseJsonDialogVisible" title="从完整响应选择出参" width="820px" :close-on-click-modal="false" append-to-body>
          <div class="response-json-picker">
            <section class="response-json-preview"><div class="response-json-picker-title"><strong>最近一次完整响应</strong><span>HTTP 响应、状态和请求头均保留在示例中</span></div><pre>{{ prettyValue(responseJsonValue) }}</pre></section>
            <section class="response-json-paths"><div class="response-json-picker-title"><strong>展开字段并写入工作区</strong><span>点击字段即可添加出参映射</span></div><button v-for="candidate in responseJsonPaths" :key="candidate.path" type="button" class="response-json-path" @click="chooseResponsePath(candidate)"><span><code>{{ candidate.path }}</code><strong>{{ candidate.name }}</strong><small>{{ candidate.type }}</small></span><em>{{ candidate.preview }}</em><Plus :size="13" /></button></section>
          </div>
        </el-dialog>

        <el-dialog v-model="routeDialogVisible" :title="routeDialogMode === 'create' ? '新建路线' : '修改路线信息'" width="500px" :close-on-click-modal="false" append-to-body>
          <div class="route-dialog-copy">{{ routeDialogMode === 'create' ? '填写路线信息后保存，路线会立即出现在左侧列表。' : '修改名称或说明，保存后会同步更新左侧路线卡片。' }}</div>
          <div class="route-dialog-form">
            <label><span>路线名称 <em>*</em></span><el-input v-model="routeDraft.name" maxlength="80" show-word-limit placeholder="例如：知识库删除" /></label>
            <label><span>路线说明</span><el-input v-model="routeDraft.description" type="textarea" :rows="3" maxlength="240" show-word-limit placeholder="说明这条路线的业务目的和执行边界" /></label>
          </div>
          <template #footer>
            <el-button @click="routeDialogVisible = false">取消</el-button>
            <el-button type="primary" :loading="routeDialogSaving" @click="saveRouteDialog">{{ routeDialogMode === 'create' ? '创建并进入编排' : '保存修改' }}</el-button>
          </template>
        </el-dialog>

        <Teleport to="body">
          <div
            v-if="deleteFlowDialogVisible"
            class="flow-confirm-backdrop"
            role="presentation"
            @click.self="closeDeleteFlowDialog"
            @keydown.esc="closeDeleteFlowDialog"
          >
            <section
              ref="deleteFlowDialogRef"
              class="flow-confirm-dialog"
              role="alertdialog"
              aria-modal="true"
              aria-labelledby="delete-flow-dialog-title"
              aria-describedby="delete-flow-dialog-description"
              tabindex="-1"
            >
              <div class="flow-confirm-header">
                <div class="flow-confirm-icon"><Trash2 :size="18" /></div>
                <div class="flow-confirm-copy">
                  <h3 id="delete-flow-dialog-title">删除路线</h3>
                  <p id="delete-flow-dialog-description">确定删除路线“{{ deleteFlowTarget?.name || '未命名路线' }}”及其运行历史吗？</p>
                </div>
              </div>
              <div class="flow-confirm-actions">
                <button type="button" class="flow-confirm-button" :disabled="deleteFlowPending" @click="closeDeleteFlowDialog">取消</button>
                <button type="button" class="flow-confirm-button is-danger" :disabled="deleteFlowPending" @click="confirmDeleteFlow">
                  {{ deleteFlowPending ? '删除中…' : '删除路线' }}
                </button>
              </div>
            </section>
          </div>
        </Teleport>
      </section>
    </section>
  </main>
</template>

<script setup lang="ts">
import { computed, defineComponent, h, nextTick, onBeforeUnmount, onMounted, reactive, ref, shallowRef, watch, type PropType } from 'vue';
import { useRoute } from 'vue-router';
import { ElMessage, ElMessageBox } from 'element-plus';
import { Handle, Position, VueFlow, type Connection, type Edge, type Node, type ViewportTransform, type VueFlowStore } from '@vue-flow/core';
import '@vue-flow/core/dist/style.css';
import '@vue-flow/core/dist/theme-default.css';
import { Braces, CheckCircle2, ChevronDown, ChevronRight, CircleAlert, CircleHelp, CirclePlay, Code2, Copy, Database, FilePlus2, GripVertical, Info, Layers3, Minus, Pencil, Plus, RefreshCw, Save, Settings2, Share2, Trash2, Workflow, Zap } from 'lucide-vue-next';
import { api, type ApiFlow, type ApiOperation, type FlowRun, type Project, type SwaggerSource, type ToolProfile, type ToolPlugin } from '../api/client';
import ToolInputFields from '../components/ToolInputFields.vue';
import FlowEdge from '../components/FlowEdge.vue';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { autocompletion, closeBrackets, closeBracketsKeymap, type Completion, type CompletionContext, type CompletionResult } from '@codemirror/autocomplete';
import { javascript } from '@codemirror/lang-javascript';
import { bracketMatching, defaultHighlightStyle, foldGutter, indentOnInput, syntaxHighlighting } from '@codemirror/language';
import { EditorState } from '@codemirror/state';
import { EditorView, drawSelection, highlightActiveLine, highlightSpecialChars, keymap, lineNumbers } from '@codemirror/view';

/**
 * Small CodeMirror editor used by API hooks. Keeping it local avoids adding a
 * second editor surface while still giving before/after hooks syntax colors,
 * bracket pairing, indentation and context-aware variable completion.
 */
const HookEditor = defineComponent({
  name: 'HookEditor',
  props: {
    modelValue: { type: String, default: '' },
    variables: { type: Array as PropType<string[]>, default: () => [] }
  },
  emits: ['update:modelValue'],
  setup(props, { attrs, emit }) {
    const host = ref<HTMLElement>();
    let editor: EditorView | undefined;

    const completionSource = (context: CompletionContext): CompletionResult | null => {
      const token = context.matchBefore(/[\w$.-]*/);
      if (!token || (token.from === token.to && !context.explicit)) return null;
      const options: Completion[] = [
        { label: 'request', type: 'variable', detail: 'before(request, vars) 请求对象' },
        { label: 'response', type: 'variable', detail: 'after(response, vars) 完整回包' },
        { label: 'vars', type: 'variable', detail: '工作区变量对象' },
        { label: 'request.body', type: 'property', detail: '请求 body' },
        { label: 'response.body', type: 'property', detail: '响应 body' },
        ...props.variables.map((name) => ({ label: `vars.${name}`, type: 'variable', detail: '当前工作区变量' as const }))
      ];
      return { from: token.from, options, validFor: /[\w$.-]*/ };
    };

    onMounted(() => {
      if (!host.value) return;
      editor = new EditorView({
        state: EditorState.create({
          doc: props.modelValue,
          extensions: [
            lineNumbers(),
            foldGutter(),
            highlightSpecialChars(),
            history(),
            drawSelection(),
            indentOnInput(),
            bracketMatching(),
            closeBrackets(),
            highlightActiveLine(),
            syntaxHighlighting(defaultHighlightStyle, { fallback: true }),
            javascript({ typescript: false }),
            autocompletion({ override: [completionSource], activateOnTyping: true }),
            keymap.of([...closeBracketsKeymap, ...defaultKeymap, ...historyKeymap, indentWithTab]),
            EditorView.lineWrapping,
            EditorView.updateListener.of((update) => {
              if (update.docChanged) emit('update:modelValue', update.state.doc.toString());
            })
          ]
        }),
        parent: host.value
      });
    });

    watch(() => props.modelValue, (value) => {
      if (!editor || value === editor.state.doc.toString()) return;
      editor.dispatch({ changes: { from: 0, to: editor.state.doc.length, insert: value } });
    });

    onBeforeUnmount(() => {
      editor?.destroy();
      editor = undefined;
    });

    return () => h('div', {
      ...attrs,
      ref: host,
      class: ['hook-code-editor', attrs.class]
    });
  }
});

const props = defineProps<{ id?: string; embedded?: boolean }>();
const route = useRoute();
const id = Number(props.id || route.params.id);
const project = ref<Project>();
const sources = ref<SwaggerSource[]>([]);
const operations = ref<ApiOperation[]>([]);
const toolProfiles = ref<ToolProfile[]>([]);
const toolPlugins = ref<ToolPlugin[]>([]);
const flows = ref<ApiFlow[]>([]);
const selected = ref<ApiFlow>();
const runs = ref<FlowRun[]>([]);
const result = ref<{ run: FlowRun; nodes: Record<string, unknown>[] }>();
const workspaceVariables = ref<Record<string, unknown>>({});
const validating = ref(false);
const running = ref(false);
const message = ref('');
const messageType = ref<'success' | 'error' | 'warning' | 'info'>('info');
const routeDialogVisible = ref(false);
const routeDialogMode = ref<'create' | 'edit'>('create');
const routeDialogSaving = ref(false);
const knowledgeFlowCreating = ref(false);
const routeEditingFlowId = ref<number>();
const routeDraft = reactive({ name: '', description: '' });
const routeDialogDefinition = ref<unknown | null>(null);
const defaultBeforeCode = 'function before(request, vars) {\n  return { request, vars };\n}';
const defaultAfterCode = 'function after(response, vars) {\n  return { response, vars };\n}';
const emptyDefinition = { version: 1, executionMode: 'graph', workspaceMemory: true, nodes: [{ id: 'request-1', type: 'API_REQUEST', position: { x: 120, y: 80 }, config: { sourceId: 0, method: 'GET', path: '/', inputs: [], outputs: [], beforeCode: defaultBeforeCode, afterCode: defaultAfterCode } }], edges: [] };
const form = reactive({ name: '', description: '', definition: JSON.stringify(emptyDefinition, null, 2), input: JSON.stringify({ message: 'hello from workbench' }, null, 2) });
const selectedNodeId = ref('');
const selectedEdgeId = ref('');
const collapsedNodeIds = ref(new Set<string>());
const apiEditingNodeId = ref('');
const apiSchemaDialogVisible = ref(false);
const apiSchemaNodeId = ref('');
const apiSchemaOperation = ref<ApiOperation>();
const apiSchemaInputCandidates = ref<ApiSchemaCandidate[]>([]);
const apiSchemaOutputCandidates = ref<ApiSchemaCandidate[]>([]);
const apiSchemaSelectedInputs = ref<string[]>([]);
const apiSchemaSelectedOutputs = ref<string[]>([]);
const responseJsonDialogVisible = ref(false);
const responseJsonNodeId = ref('');
const responseJsonValue = ref<unknown>(undefined);
interface ResponsePathCandidate { path: string; name: string; type: string; preview: string; }
const responseJsonPaths = ref<ResponsePathCandidate[]>([]);
const deleteFlowDialogVisible = ref(false);
const deleteFlowPending = ref(false);
const deleteFlowTarget = ref<ApiFlow>();
const deleteFlowDialogRef = ref<HTMLElement | null>(null);
const draggingNodeId = ref('');
const sequenceCanvasRef = ref<HTMLElement | null>(null);
const sequencePanning = ref(false);
const sequencePanOffset = ref({ x: 0, y: 0 });
const sequenceZoomMin = 0.5;
const sequenceZoomMax = 1.6;
const sequenceZoomStep = 0.1;
const sequenceZoom = ref(1);
const sequenceZoomLabel = computed(() => `${Math.round(sequenceZoom.value * 100)}%`);
const sequenceCanvasContentStyle = computed(() => ({ transform: `translate3d(${sequencePanOffset.value.x}px, ${sequencePanOffset.value.y}px, 0) scale(${sequenceZoom.value})` }));
let sequencePanState: { x: number; y: number; offsetX: number; offsetY: number } | null = null;
// FastGPT keeps the workflow canvas at a one-time fit-to-content viewport. The
// controls below operate on that viewport directly instead of scaling a
// detached sequence preview.
const flowZoomMin = 0.1;
const flowZoomMax = 3;
const flowZoom = ref(1);
const flowZoomLabel = computed(() => `${Math.round(flowZoom.value * 100)}%`);
const flowViewportStore = shallowRef<VueFlowStore>();
const flowFitPending = ref(true);
let flowFitTimer: ReturnType<typeof setTimeout> | undefined;
const nodeTypes = ['API_REQUEST'];
const nodeTypeLabels: Record<string, string> = { API_REQUEST: '接口任务' };
const edgeTypes = { button: FlowEdge };
interface ApiSchemaCandidate {
  key: string;
  name: string;
  location: string;
  path: string;
  type: string;
  required: boolean;
  description?: string;
}
const codeDataTypes = ['string', 'number', 'boolean', 'object', 'array', 'any'];
const defaultCodeTemplate = 'function main(value) {\n  return { result: value };\n}';
const executionMode = computed({ get: () => { try { const definition = JSON.parse(form.definition); return definition.executionMode === 'graph' || (definition.executionMode === undefined && Array.isArray(definition.edges) && definition.edges.length) ? 'graph' : 'sequence'; } catch { return 'sequence'; } }, set: (value: string) => { try { const definition = readDefinition(); definition.executionMode = value; if (value === 'sequence') delete definition.edges; setDefinition(definition); } catch (error) { showError(error); } } });
const workspaceMemory = computed({ get: () => { try { return JSON.parse(form.definition).workspaceMemory === true; } catch { return false; } }, set: (value: boolean) => { try { const definition = readDefinition(); setDefinition({ ...definition, workspaceMemory: value }); } catch (error) { showError(error); } } });
const selectedConfigText = ref('{}');
const parsedNodes = computed(() => { try { const value = JSON.parse(form.definition) as { nodes?: unknown }; return Array.isArray(value.nodes) ? value.nodes.filter((node): node is Record<string, unknown> => Boolean(node) && typeof node === 'object') : []; } catch { return []; } });
const graphError = computed(() => { try { const value = JSON.parse(form.definition) as { nodes?: unknown }; return Array.isArray(value.nodes) ? '' : '流程定义需要包含 nodes 数组'; } catch { return '流程定义 JSON 格式无效'; } });
const graphNodes = computed<Node[]>(() => parsedNodes.value.map((node, index) => { const nodeId = typeof node.id === 'string' ? node.id : `node-${index + 1}`; const latest = result.value?.nodes.find((item) => item.nodeId === nodeId); const position = node.position && typeof node.position === 'object' ? node.position as { x?: number; y?: number } : {}; return { id: nodeId, type: 'api', position: { x: position.x ?? 120, y: position.y ?? 50 + index * 540 }, data: { id: nodeId, label: nodeId, type: String(node.type || 'UNKNOWN'), status: String(latest?.status || 'idle').toLowerCase(), statusLabel: latest?.status || '等待执行' }, selected: selectedNodeId.value === nodeId }; }));
const graphEdges = computed<Edge[]>(() => {
  try {
    const value = JSON.parse(form.definition) as { nodes?: Record<string, unknown>[]; edges?: Edge[]; executionMode?: string };
    const definition = { ...value, nodes: Array.isArray(value.nodes) ? value.nodes : parsedNodes.value } as { nodes: Record<string, unknown>[]; edges?: Edge[] };
    const raw = Array.isArray(value.edges)
      ? value.edges
      : parsedNodes.value.slice(1).map((node, index) => ({ id: `legacy-${index}`, source: String(parsedNodes.value[index].id ?? `node-${index}`), target: String(node.id ?? `node-${index + 1}`), style: { stroke: '#8faeff', strokeWidth: 3.5 } }));
    return raw.map(edge => {
      // Older definitions do not store handle ids.  Resolve them at render time
      // from the current card positions so a card moved above/below another one
      // immediately switches to top/bottom anchors, even before the next save.
      const automatic = edge.source && edge.target
        ? autoConnectionHandles(String(edge.source), String(edge.target), definition)
        : undefined;
      const handles = automatic && !['true', 'false'].includes(String((edge as Edge).sourceHandle || '')) ? automatic : {};
      return { ...edge, ...handles, type: 'button', selected: edge.id === selectedEdgeId.value, interactionWidth: 32, style: { ...(edge.style || {}), stroke: '#8faeff', strokeWidth: 3.5 }, data: { ...((edge as Edge).data || {}), onRemove: removeGraphEdgeById, onSelect: selectGraphEdgeById } };
    });
  } catch { return []; }
});
const selectedNode = computed(() => parsedNodes.value.find((node, index) => String(node.id ?? `node-${index + 1}`) === selectedNodeId.value));
const selectedNodeResult = computed(() => selectedNode.value ? nodeResult(String(selectedNode.value.id)) : undefined);
const latestOutput = computed(() => selectedNodeResult.value || (result.value ? { run: result.value.run, nodes: result.value.nodes } : undefined));
const selectedToolFields = computed(() => { try { const profile = toolProfiles.value.find(item => item.id === JSON.parse(selectedConfigText.value).profileId); return toolPlugins.value.find(item => item.manifest.id === profile?.pluginId)?.manifest.inputs || []; } catch { return []; } });
const selectedToolInput = computed(() => { try { return JSON.parse(selectedConfigText.value).input || {}; } catch { return {}; } });
const workspaceVariableEntries = computed(() => Object.entries(workspaceVariables.value).sort(([left], [right]) => left.localeCompare(right)));
const codeInputs = computed(() => { try { const value = JSON.parse(selectedConfigText.value); return Array.isArray(value.inputs) ? value.inputs as Array<Record<string, unknown>> : []; } catch { return []; } });
const codeOutputs = computed(() => { try { const value = JSON.parse(selectedConfigText.value); return Array.isArray(value.outputs) ? value.outputs as Array<Record<string, unknown>> : []; } catch { return []; } });
const apiInputs = computed(() => { try { const value = JSON.parse(selectedConfigText.value); return Array.isArray(value.inputs) ? value.inputs as Array<Record<string, unknown>> : []; } catch { return []; } });
const apiOutputs = computed(() => { try { const value = JSON.parse(selectedConfigText.value); return Array.isArray(value.outputs) ? value.outputs as Array<Record<string, unknown>> : []; } catch { return []; } });
const apiOperationValue = computed(() => { const sourceId = Number(selectedConfigValue('sourceId', 0)); const method = String(selectedConfigValue('method', 'GET')); const path = String(selectedConfigValue('path', '/')); return `${sourceId}|${method}|${path}`; });
function codeNodeConfig(nodeId: string) { const node = parsedNodes.value.find(item => String(item.id) === nodeId); return (node?.config && typeof node.config === 'object' ? node.config : {}) as Record<string, unknown>; }
function codeNodeInputs(nodeId: string) { const value = codeNodeConfig(nodeId).inputs; return Array.isArray(value) ? value as Array<Record<string, unknown>> : []; }
function codeNodeOutputs(nodeId: string) { const value = codeNodeConfig(nodeId).outputs; return Array.isArray(value) ? value as Array<Record<string, unknown>> : []; }
function removeCodeNodeArray(nodeId: string, key: 'inputs' | 'outputs', index: number) {
  try {
    const definition = readDefinition();
    const node = definition.nodes.find(item => String(item.id) === nodeId);
    if (!node) return;
    const config = node.config && typeof node.config === 'object' ? JSON.parse(JSON.stringify(node.config)) as Record<string, unknown> : {};
    const list = Array.isArray(config[key]) ? config[key] as unknown[] : [];
    config[key] = list.filter((_, itemIndex) => itemIndex !== index);
    node.config = config;
    setDefinition(definition);
    selectedNodeId.value = nodeId;
    selectedConfigText.value = JSON.stringify(config, null, 2);
  } catch (error) { showError(error); }
}
function removeCodeNodeInput(nodeId: string, index: number) { removeCodeNodeArray(nodeId, 'inputs', index); }
function removeCodeNodeOutput(nodeId: string, index: number) { removeCodeNodeArray(nodeId, 'outputs', index); }
function apiNodeConfig(nodeId: string) { const node = parsedNodes.value.find(item => String(item.id) === nodeId); return (node?.config && typeof node.config === 'object' ? node.config : {}) as Record<string, unknown>; }
function apiNodeInputs(nodeId: string) { const value = apiNodeConfig(nodeId).inputs; return Array.isArray(value) ? value as Array<Record<string, unknown>> : []; }
function apiNodeOutputs(nodeId: string) { const value = apiNodeConfig(nodeId).outputs; return Array.isArray(value) ? value as Array<Record<string, unknown>> : []; }
function apiHookVariableNames(nodeId: string) {
  const config = apiNodeConfig(nodeId);
  const inputNames = apiNodeInputs(nodeId).map(item => String(item.name || '')).filter(Boolean);
  const assignedNames = apiNodeOutputs(nodeId).map(item => String(item.assign || '').replace(/^vars\./, '')).filter(Boolean);
  const persistedNames = Object.keys(workspaceVariables.value);
  const explicitNames = Array.isArray(config.hookVariables) ? config.hookVariables.map(value => String(value || '')).filter(Boolean) : [];
  return Array.from(new Set([...persistedNames, ...inputNames, ...assignedNames, ...explicitNames]));
}
function apiNodeTitle(nodeId: string, index: number) { const config = apiNodeConfig(nodeId); const operation = operations.value.find(item => item.sourceId === Number(config.sourceId) && item.method === String(config.method || 'GET') && item.path === String(config.path || '/')); return operation?.operationId || `接口任务 #${index + 1}`; }
function apiNodeIndex(nodeId: string) { const index = parsedNodes.value.findIndex(item => String(item.id) === nodeId); return index < 0 ? 1 : index + 1; }
function apiNodeOperationValue(nodeId: string) { const config = apiNodeConfig(nodeId); const sourceId = Number(config.sourceId || 0); const method = String(config.method || 'GET'); const path = String(config.path || '/'); return operations.value.some(item => item.sourceId === sourceId && item.method === method && item.path === path) ? `${sourceId}|${method}|${path}` : ''; }
function beginApiEdit(nodeId: string) { selectedNodeId.value = nodeId; apiEditingNodeId.value = nodeId; }
function asObject(value: unknown): Record<string, unknown> | undefined { return value && typeof value === 'object' && !Array.isArray(value) ? value as Record<string, unknown> : undefined; }
function schemaType(value: unknown): string { const schema = asObject(value); if (!schema) return 'any'; if (typeof schema.type === 'string') return schema.type; if (schema.$ref && typeof schema.$ref === 'string') return schema.$ref.split('/').pop() || 'object'; if (Array.isArray(schema.enum)) return 'string'; return 'object'; }
function schemaDescription(value: unknown): string | undefined { const description = asObject(value)?.description; return typeof description === 'string' ? description : undefined; }
function schemaProperties(value: unknown): Record<string, unknown> { const properties = asObject(asObject(value)?.properties); return properties || {}; }
function firstContentSchema(value: unknown): unknown {
  const content = asObject(asObject(value)?.content);
  if (!content) return undefined;
  const media = Object.values(content).map(asObject).find(Boolean);
  return media?.schema;
}
function schemaFieldCandidates(schemaValue: unknown, location: string, pathPrefix: string, fallbackName: string, required = false): ApiSchemaCandidate[] {
  const schema = asObject(schemaValue);
  const properties = schemaProperties(schema);
  const entries = Object.entries(properties);
  if (!entries.length) return [{ key: `${location}:${fallbackName}:${pathPrefix}`, name: fallbackName, location, path: pathPrefix, type: schemaType(schema), required, description: schemaDescription(schema) }];
  const requiredNames = new Set(Array.isArray(schema?.required) ? schema.required.filter((item): item is string => typeof item === 'string') : []);
  return entries.map(([name, property]) => ({ key: `${location}:${name}:${pathPrefix}.${name}`, name, location, path: `${pathPrefix}.${name}`, type: schemaType(property), required: required || requiredNames.has(name), description: schemaDescription(property) }));
}
function apiSchemaInputs(operation: ApiOperation): ApiSchemaCandidate[] {
  const candidates: ApiSchemaCandidate[] = [];
  const parameters = Array.isArray(operation.parameters) ? operation.parameters : [];
  parameters.forEach((value, index) => {
    const parameter = asObject(value);
    if (!parameter) return;
    const name = typeof parameter.name === 'string' && parameter.name.trim() ? parameter.name : `param${index + 1}`;
    const location = typeof parameter.in === 'string' ? parameter.in : 'query';
    const schema = parameter.schema || parameter;
    const bodyCandidates = location === 'body' ? schemaFieldCandidates(schema, 'body', 'body', name, Boolean(parameter.required)) : [{ key: `${location}:${name}`, name, location, path: `${location}.${name}`, type: schemaType(schema), required: Boolean(parameter.required), description: schemaDescription(parameter) }];
    candidates.push(...bodyCandidates);
  });
  const requestBody = asObject(operation.requestBody);
  if (requestBody) candidates.push(...schemaFieldCandidates(firstContentSchema(requestBody), 'body', 'body', 'body', Boolean(requestBody.required)));
  return Array.from(new Map(candidates.map(candidate => [`${candidate.location}:${candidate.name}`, candidate])).values());
}
function apiSchemaOutputs(operation: ApiOperation): ApiSchemaCandidate[] {
  const responses = asObject(operation.responses) || {};
  const responseEntry = Object.entries(responses).sort(([left], [right]) => {
    const score = (status: string) => status === 'default' ? 3 : status.startsWith('2') ? 0 : 1;
    return score(left) - score(right);
  })[0]?.[1];
  const schema = firstContentSchema(responseEntry) || asObject(responseEntry)?.schema;
  if (!schema) return [];
  const root: ApiSchemaCandidate = { key: 'body:$:response', name: 'response', location: 'body', path: '$', type: schemaType(schema), required: true, description: '完整 HTTP 响应体' };
  const fields = schemaProperties(schema);
  return Object.keys(fields).length ? [root, ...schemaFieldCandidates(schema, 'body', 'body', 'result')] : [root];
}
function openApiSchemaPicker(nodeId: string) {
  const config = apiNodeConfig(nodeId);
  const operation = operations.value.find(item => item.sourceId === Number(config.sourceId) && item.method === String(config.method || 'GET') && item.path === String(config.path || '/'));
  if (!operation) { ElMessage.warning('请先选择一个接口，再导入文档参数'); return; }
  apiSchemaNodeId.value = nodeId;
  apiSchemaOperation.value = operation;
  apiSchemaInputCandidates.value = apiSchemaInputs(operation);
  apiSchemaOutputCandidates.value = apiSchemaOutputs(operation);
  apiSchemaSelectedInputs.value = [];
  apiSchemaSelectedOutputs.value = [];
  apiSchemaDialogVisible.value = true;
}
function selectAllApiSchema(kind: 'inputs' | 'outputs') { if (kind === 'inputs') apiSchemaSelectedInputs.value = apiSchemaInputCandidates.value.map(item => item.key); else apiSchemaSelectedOutputs.value = apiSchemaOutputCandidates.value.map(item => item.key); }
function clearApiSchemaSelection() { apiSchemaSelectedInputs.value = []; apiSchemaSelectedOutputs.value = []; }
function importSelectedApiSchema() {
  const inputKeys = new Set(apiSchemaSelectedInputs.value);
  const outputKeys = new Set(apiSchemaSelectedOutputs.value);
  const inputs = apiSchemaInputCandidates.value.filter(item => inputKeys.has(item.key));
  const outputs = apiSchemaOutputCandidates.value.filter(item => outputKeys.has(item.key));
  if (!inputs.length && !outputs.length) { ElMessage.warning('请至少选择一个入参或出参'); return; }
  mutateApiNodeConfig(apiSchemaNodeId.value, config => {
    const existingInputs = Array.isArray(config.inputs) ? JSON.parse(JSON.stringify(config.inputs)) as Array<Record<string, unknown>> : [];
    const existingOutputs = Array.isArray(config.outputs) ? JSON.parse(JSON.stringify(config.outputs)) as Array<Record<string, unknown>> : [];
    for (const item of inputs) if (!existingInputs.some(entry => String(entry.name || '') === item.name && String(entry.location || 'query') === item.location)) existingInputs.push({ name: item.name, mode: 'reference', reference: `\${input.${item.name}}`, location: item.location, schemaType: item.type, required: item.required, docPath: item.path, description: item.description || '' });
    for (const item of outputs) if (!existingOutputs.some(entry => String(entry.path || '') === item.path)) existingOutputs.push({ name: item.name, path: item.path, assign: `vars.${item.name}`, schemaType: item.type, required: item.required, description: item.description || '' });
    config.inputs = existingInputs;
    config.outputs = existingOutputs;
  });
  apiSchemaDialogVisible.value = false;
  ElMessage.success(`已导入 ${inputs.length + outputs.length} 个文档参数`);
}
function graphifyDefinition(value: unknown) { const definition = JSON.parse(JSON.stringify(value || emptyDefinition)) as Record<string, unknown> & { nodes: Record<string, unknown>[]; edges?: Edge[] }; definition.executionMode = 'graph'; definition.nodes = Array.isArray(definition.nodes) ? definition.nodes : []; definition.nodes.forEach((node, index) => { if (!node.position || typeof node.position !== 'object') node.position = { x: 120, y: 50 + index * 460 }; }); const existingEdges = Array.isArray(definition.edges) ? definition.edges : []; definition.edges = existingEdges.length ? existingEdges : definition.nodes.slice(1).map((node, index) => ({ id: `edge-${String(definition.nodes[index]?.id || index)}-${String(node.id || index + 1)}`, source: String(definition.nodes[index]?.id || `node-${index}`), target: String(node.id || `node-${index + 1}`) })); return definition; }
function toggleNodeCollapsed(nodeId: string) { const next = new Set(collapsedNodeIds.value); if (next.has(nodeId)) next.delete(nodeId); else next.add(nodeId); collapsedNodeIds.value = next; }
function mutateApiNodeConfig(nodeId: string, mutate: (config: Record<string, unknown>) => void) { try { const definition = readDefinition(); const node = definition.nodes.find(item => String(item.id) === nodeId); if (!node) return; const config = node.config && typeof node.config === 'object' ? JSON.parse(JSON.stringify(node.config)) as Record<string, unknown> : {}; mutate(config); node.config = config; setDefinition(definition); selectedNodeId.value = nodeId; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function updateApiCardArray(nodeId: string, key: 'inputs' | 'outputs', index: number, field: string, value: unknown) { mutateApiNodeConfig(nodeId, config => { const list = Array.isArray(config[key]) ? JSON.parse(JSON.stringify(config[key])) as Array<Record<string, unknown>> : []; if (!list[index]) return; list[index][field] = value; config[key] = list; }); }
function addApiCardInput(nodeId: string) { const count = apiNodeInputs(nodeId).length + 1; mutateApiNodeConfig(nodeId, config => { const list = Array.isArray(config.inputs) ? JSON.parse(JSON.stringify(config.inputs)) as Array<Record<string, unknown>> : []; list.push({ name: `param${count}`, mode: 'reference', reference: '${vars.value}', location: 'query' }); config.inputs = list; }); }
function removeApiCardInput(nodeId: string, index: number) { mutateApiNodeConfig(nodeId, config => { config.inputs = (Array.isArray(config.inputs) ? config.inputs : []).filter((_: unknown, itemIndex: number) => itemIndex !== index); }); }
function clearApiCardInputReference(nodeId: string, index: number) { updateApiCardArray(nodeId, 'inputs', index, 'reference', ''); }
function addApiCardOutput(nodeId: string) { const count = apiNodeOutputs(nodeId).length + 1; mutateApiNodeConfig(nodeId, config => { const list = Array.isArray(config.outputs) ? JSON.parse(JSON.stringify(config.outputs)) as Array<Record<string, unknown>> : []; list.push({ name: `response${count}`, path: '$', assign: `vars.response${count}` }); config.outputs = list; }); }
function removeApiCardOutput(nodeId: string, index: number) { mutateApiNodeConfig(nodeId, config => { config.outputs = (Array.isArray(config.outputs) ? config.outputs : []).filter((_: unknown, itemIndex: number) => itemIndex !== index); }); }
function clearApiCardOutputAssignment(nodeId: string, index: number) { updateApiCardArray(nodeId, 'outputs', index, 'assign', ''); }
function apiCardOutputVariable(item: Record<string, unknown>) {
  if (Object.prototype.hasOwnProperty.call(item, 'assign')) return String(item.assign || '').replace(/^vars\./, '');
  return String(item.name || 'result');
}
function updateApiCardOutputVariable(nodeId: string, index: number, value: unknown) {
  const name = String(value ?? '').trim().replace(/^vars\./, '');
  updateApiCardArray(nodeId, 'outputs', index, 'assign', name ? `vars.${name}` : '');
}
function updateApiCardConfig(nodeId: string, field: string, value: unknown) { mutateApiNodeConfig(nodeId, config => { config[field] = value; }); }
function chooseApiOperationForNode(nodeId: string, value: string) { const [sourceId, method, ...pathParts] = String(value).split('|'); const operation = operations.value.find(item => item.sourceId === Number(sourceId) && item.method === method && item.path === pathParts.join('|')); if (!operation) return; mutateApiNodeConfig(nodeId, config => { config.sourceId = operation.sourceId; config.method = operation.method; config.path = operation.path; config.summary = operation.summary || ''; }); apiEditingNodeId.value = ''; }
function debugNode(nodeId: string) { selectedNodeId.value = nodeId; void saveAndRun(); }

function setToolInput(input: Record<string, unknown>) { try { const config = JSON.parse(selectedConfigText.value); config.input = input; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function setDefinition(value: Record<string, unknown>) { form.definition = JSON.stringify(value, null, 2); result.value = undefined; }
function readDefinition() { return JSON.parse(form.definition) as Record<string, unknown> & { nodes: Record<string, unknown>[]; edges?: Edge[] }; }
function chooseToolProfile(profileId: number) { try { const config = JSON.parse(selectedConfigText.value); config.profileId = profileId; delete config.profileBinding; const profile = toolProfiles.value.find(item => item.id === profileId); const fields = toolPlugins.value.find(item => item.manifest.id === profile?.pluginId)?.manifest.inputs || []; config.input = Object.fromEntries(fields.map(field => [field.key, '${input.' + field.key + '}'])); selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function defaultConfig(type: string) { if (type === 'API_REQUEST') { const operation = operations.value[0]; return { sourceId: operation?.sourceId ?? sources.value.find((source) => source.enabled)?.id ?? 0, method: operation?.method || 'GET', path: operation?.path || '/', summary: operation?.summary || '', inputs: [], outputs: [], beforeCode: defaultBeforeCode, afterCode: defaultAfterCode }; } if (type === 'TOOL') { const profile = toolProfiles.value[0]; const fields = toolPlugins.value.find(item => item.manifest.id === profile?.pluginId)?.manifest.inputs || []; return { profileId: profile?.id ?? 0, input: fields.length ? Object.fromEntries(fields.map(field => [field.key, '${input.' + field.key + '}'])) : { value: '${input.value}' } }; } if (type === 'DATA_TRANSFORM') return { from: '${input.value}', assign: 'vars.result', operation: 'identity' }; if (type === 'SET_VARIABLE') return { name: 'value', value: '${input.value}' }; if (type === 'ASSERT') return { left: '${input.value}', operator: 'not_null' }; if (type === 'CONDITION') return { left: '${input.enabled}', operator: 'eq', right: true }; if (type === 'CODE_RUN') return { language: 'javascript', inputs: [{ name: 'value', reference: '${input.value}', type: 'any' }], code: defaultCodeTemplate, outputs: [{ name: 'result', type: 'any' }], catchError: false }; return { items: '${input.items}', assign: 'vars.items' }; }
function insertNodeAt(requestedIndex: number) {
  try {
    const definition = readDefinition();
    const nodes = definition.nodes;
    const index = Math.max(0, Math.min(requestedIndex, nodes.length));
    const previousId = index > 0 ? String(nodes[index - 1]?.id || '') : '';
    const nextId = index < nodes.length ? String(nodes[index]?.id || '') : '';
    const type = 'API_REQUEST';
    const base = type.toLowerCase().replaceAll('_', '-');
    let suffix = nodes.length + 1;
    while (nodes.some((node) => node.id === `${base}-${suffix}`)) suffix += 1;
    const newId = `${base}-${suffix}`;
    const previousPosition = nodes[index - 1]?.position && typeof nodes[index - 1].position === 'object' ? nodes[index - 1].position as { x?: number; y?: number } : undefined;
    const nextPosition = nodes[index]?.position && typeof nodes[index].position === 'object' ? nodes[index].position as { x?: number; y?: number } : undefined;
    const position = previousPosition
      ? { x: previousPosition.x ?? 120, y: (previousPosition.y ?? 50) + 380 }
      : nextPosition
        ? { x: nextPosition.x ?? 120, y: Math.max(40, (nextPosition.y ?? 50) - 380) }
        : { x: 120, y: 50 };
    nodes.splice(index, 0, { id: newId, type, config: defaultConfig(type), position });
    const edges = Array.isArray(definition.edges) ? definition.edges.filter(edge => !(edge.source === previousId && edge.target === nextId)) : [];
    if (previousId) {
      const handles = autoConnectionHandles(previousId, newId, definition);
      edges.push({ id: `edge-${previousId}-${newId}`, source: previousId, target: newId, ...handles });
    }
    if (nextId) {
      const handles = autoConnectionHandles(newId, nextId, definition);
      edges.push({ id: `edge-${newId}-${nextId}`, source: newId, target: nextId, ...handles });
    }
    definition.edges = edges;
    setDefinition(definition);
    selectedNodeId.value = newId;
    apiEditingNodeId.value = newId;
  } catch (error) { showError(error); }
}
function openNodeInsertAfterNode(nodeId: string) { const index = parsedNodes.value.findIndex(node => String(node.id) === nodeId); insertNodeAt(index < 0 ? parsedNodes.value.length : index + 1); }
function moveNode(index: number, delta: number) { try { const definition = readDefinition(); const target = index + delta; if (target < 0 || target >= definition.nodes.length) return; const [node] = definition.nodes.splice(index, 1); definition.nodes.splice(target, 0, node); setDefinition(definition); selectedNodeId.value = String(node.id); } catch (error) { showError(error); } }
function dropNode(targetId: string) { const sourceId = draggingNodeId.value; draggingNodeId.value = ''; if (!sourceId || sourceId === targetId) return; try { const definition = readDefinition(); const from = definition.nodes.findIndex(node => node.id === sourceId); const to = definition.nodes.findIndex(node => node.id === targetId); if (from < 0 || to < 0) return; const [node] = definition.nodes.splice(from, 1); definition.nodes.splice(to, 0, node); setDefinition(definition); selectedNodeId.value = sourceId; } catch (error) { showError(error); } }
function startSequencePan(event: PointerEvent) {
  const canvas = sequenceCanvasRef.value;
  const target = event.target;
  if (!canvas || !(target instanceof HTMLElement) || target.closest('.sequence-step, button, input, textarea, select, .el-select, .el-input')) return;
  sequencePanning.value = true;
  sequencePanState = { x: event.clientX, y: event.clientY, offsetX: sequencePanOffset.value.x, offsetY: sequencePanOffset.value.y };
  canvas.setPointerCapture(event.pointerId);
}

function handleFlowInit(store: VueFlowStore) {
  flowViewportStore.value = store;
  flowZoom.value = store.viewport.value.zoom;
  scheduleGraphFit();
}

function handleNodesInitialized() {
  if (flowFitPending.value) scheduleGraphFit();
}

function handleViewportChange(viewport: ViewportTransform) {
  flowZoom.value = viewport.zoom;
}

function scheduleGraphFit() {
  flowFitPending.value = true;
  if (flowFitTimer) clearTimeout(flowFitTimer);
  flowFitTimer = setTimeout(() => { void fitGraphToContent(); }, 0);
}

async function fitGraphToContent(force = false) {
  const store = flowViewportStore.value;
  if (!store || (!force && !flowFitPending.value)) return;
  await nextTick();
  await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
  if (!store.getNodes.value.length) return;
  const fitted = await store.fitView({ padding: 0.3, duration: 0 });
  if (fitted) {
    flowFitPending.value = false;
    flowZoom.value = store.viewport.value.zoom;
  }
}

async function zoomGraph(direction: -1 | 1) {
  const store = flowViewportStore.value;
  if (!store) return;
  if (direction < 0) await store.zoomOut({ duration: 120 });
  else await store.zoomIn({ duration: 120 });
  flowZoom.value = store.viewport.value.zoom;
}

function zoomSequence(delta: number) {
  const next = Math.min(sequenceZoomMax, Math.max(sequenceZoomMin, Number((sequenceZoom.value + delta).toFixed(2))));
  sequenceZoom.value = next;
}

function resetSequenceViewport() {
  sequenceZoom.value = 1;
  sequencePanOffset.value = { x: 0, y: 0 };
}

function handleSequenceWheel(event: WheelEvent) {
  event.preventDefault();
  const delta = event.deltaY < 0 ? sequenceZoomStep : -sequenceZoomStep;
  zoomSequence(delta);
}
function moveSequencePan(event: PointerEvent) {
  const canvas = sequenceCanvasRef.value;
  if (!canvas || !sequencePanning.value || !sequencePanState) return;
  sequencePanOffset.value = { x: sequencePanState.offsetX + event.clientX - sequencePanState.x, y: sequencePanState.offsetY + event.clientY - sequencePanState.y };
}
function endSequencePan(event?: PointerEvent) {
  const canvas = sequenceCanvasRef.value;
  if (canvas && event && canvas.hasPointerCapture(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
  sequencePanning.value = false;
  sequencePanState = null;
}
type GraphNodeRect = { x: number; y: number; width: number; height: number };
type GraphSide = 'top' | 'right' | 'bottom' | 'left';

/**
 * Use the measured Vue Flow dimensions when available.  Falling back to the
 * card's known width keeps saved definitions useful before the first render.
 */
function graphNodeRect(nodeId: string, definition: { nodes: Record<string, unknown>[] }, override?: Node): GraphNodeRect {
  const runtime = flowViewportStore.value?.getNodes.value.find((node) => node.id === nodeId);
  const saved = definition.nodes.find((node) => String(node.id) === nodeId);
  type RuntimeNode = Node & { computedPosition?: { x?: number; y?: number }; dimensions?: { width?: number; height?: number }; width?: number; height?: number };
  const savedPosition = saved?.position && typeof saved.position === 'object' ? saved.position as { x?: number; y?: number } : undefined;
  // The persisted definition is updated synchronously on drag-stop, while
  // Vue Flow's measured node list may still contain the previous frame's
  // computed position. Prefer the saved position so anchor recalculation does
  // not lag one drag behind. The explicit override is used for the node that
  // emitted the drag event before the definition has been written.
  const source = (override || runtime) as RuntimeNode | undefined;
  const sourcePosition = source?.computedPosition || source?.position;
  const position = savedPosition || sourcePosition;
  const dimensions = source?.dimensions || {};
  return {
    x: Number(position?.x ?? 120),
    y: Number(position?.y ?? 50),
    width: Number(dimensions.width ?? source?.width ?? 666),
    height: Number(dimensions.height ?? source?.height ?? 420)
  };
}

function sideFromCenters(source: GraphNodeRect, target: GraphNodeRect): { source: GraphSide; target: GraphSide } {
  const sourceRight = source.x + source.width;
  const sourceBottom = source.y + source.height;
  const targetRight = target.x + target.width;
  const targetBottom = target.y + target.height;
  const xOverlap = target.x < sourceRight && targetRight > source.x;
  const yOverlap = target.y < sourceBottom && targetBottom > source.y;
  const dx = (target.x + target.width / 2) - (source.x + source.width / 2);
  const dy = (target.y + target.height / 2) - (source.y + source.height / 2);

  // When one axis overlaps, the other axis is unambiguous. This is the common
  // vertical-stack case and prevents a small horizontal offset from selecting
  // a side anchor instead of the top/bottom anchor.
  if (xOverlap && !yOverlap) return dy >= 0 ? { source: 'bottom', target: 'top' } : { source: 'top', target: 'bottom' };
  if (!xOverlap && yOverlap) return dx >= 0 ? { source: 'right', target: 'left' } : { source: 'left', target: 'right' };

  // For diagonally separated cards, use the nearest pair of rectangle edges
  // instead of center distance. This keeps the chosen handles stable while a
  // card is dragged across a diagonal and switches as soon as the nearest side
  // changes.
  const xGap = dx >= 0 ? Math.max(0, target.x - sourceRight) : Math.max(0, source.x - targetRight);
  const yGap = dy >= 0 ? Math.max(0, target.y - sourceBottom) : Math.max(0, source.y - targetBottom);
  if (xGap < yGap) return dx >= 0 ? { source: 'right', target: 'left' } : { source: 'left', target: 'right' };
  if (yGap < xGap) return dy >= 0 ? { source: 'bottom', target: 'top' } : { source: 'top', target: 'bottom' };
  if (Math.abs(dx) >= Math.abs(dy)) return dx >= 0 ? { source: 'right', target: 'left' } : { source: 'left', target: 'right' };
  return dy >= 0 ? { source: 'bottom', target: 'top' } : { source: 'top', target: 'bottom' };
}

/** Every card side has an explicit id; this avoids Vue Flow falling back to
 * the first (top) handle when an older edge omitted sourceHandle/targetHandle. */
function sideHandle(kind: 'source' | 'target', side: GraphSide): string {
  return `${kind}-${side}`;
}

function autoConnectionHandles(sourceId: string, targetId: string, definition: { nodes: Record<string, unknown>[] }, movedNode?: Node) {
  const sourceNode = definition.nodes.find((node) => String(node.id) === sourceId);
  if (sourceNode?.type === 'CONDITION') return undefined;
  const sourceRect = graphNodeRect(sourceId, definition, movedNode?.id === sourceId ? movedNode : undefined);
  const targetRect = graphNodeRect(targetId, definition, movedNode?.id === targetId ? movedNode : undefined);
  const sides = sideFromCenters(sourceRect, targetRect);
  return { sourceHandle: sideHandle('source', sides.source), targetHandle: sideHandle('target', sides.target) };
}

function connectNodes(connection: Connection) {
  if (!connection.source || !connection.target || connection.source === connection.target) return;
  try {
    const definition = readDefinition();
    const edges = Array.isArray(definition.edges) ? definition.edges : graphEdges.value.map((edge) => ({ ...edge }));
    const sourceNode = definition.nodes.find((node) => node.id === connection.source);
    if (sourceNode?.type === 'CONDITION' && !['true', 'false'].includes(connection.sourceHandle || '')) {
      showError(new Error('条件节点请选择 true 或 false 输出端口'));
      return;
    }
    // The handle the pointer happened to start on is only a gesture. Persist
    // the side nearest the destination so moving either card can recalculate
    // the relationship consistently.
    const automatic = autoConnectionHandles(connection.source, connection.target, definition);
    const sourceHandle = automatic?.sourceHandle ?? connection.sourceHandle ?? undefined;
    const targetHandle = automatic?.targetHandle ?? connection.targetHandle ?? undefined;
    // Treat an edge without handle ids as the same relationship while loading
    // older definitions. The next position update or save writes the explicit
    // four-way ids, so reconnecting an existing legacy edge must not duplicate it.
    if (edges.some((edge) => edge.source === connection.source && edge.target === connection.target && (
      (edge.sourceHandle === sourceHandle && edge.targetHandle === targetHandle)
      || (edge.sourceHandle == null && edge.targetHandle == null)
    ))) return;
    definition.edges = [...edges, { id: `edge-${crypto.randomUUID()}`, source: connection.source, target: connection.target, sourceHandle, targetHandle }];
    setDefinition(definition);
  } catch (error) { showError(error); }
}

function persistNodePosition(event: { node: Node }) {
  try {
    const definition = readDefinition();
    const node = definition.nodes.find((item) => item.id === event.node.id);
    if (!node) return;
    node.position = event.node.position;
    // A card can be moved around any side of its neighbour. Recompute both
    // ends of every attached edge instead of leaving the original anchor.
    if (Array.isArray(definition.edges)) {
      definition.edges = definition.edges.map((edge) => {
        if (edge.source === event.node.id || edge.target === event.node.id) {
          const automatic = autoConnectionHandles(String(edge.source), String(edge.target), definition, event.node);
          if (automatic) return { ...edge, ...automatic };
        }
        return edge;
      });
    }
    setDefinition(definition);
  } catch (error) { showError(error); }
}
function selectGraphNode(event: { node: Node }) { selectedNodeId.value = event.node.id; }
function selectGraphEdgeById(edgeId: string) { selectedEdgeId.value = edgeId; }
function selectGraphEdge(event: { edge: Edge }) { selectGraphEdgeById(event.edge.id); }
function removeGraphEdgeById(edgeId: string) { try { const definition = readDefinition(); definition.edges = (Array.isArray(definition.edges) ? definition.edges : []).filter(edge => edge.id !== edgeId); selectedEdgeId.value = ''; setDefinition(definition); } catch (error) { showError(error); } }
function removeGraphEdge(event: { edge: Edge }) { removeGraphEdgeById(event.edge.id); }
function unlinkSequenceRelation(index: number) { try { const definition = readDefinition(); const sourceId = String(definition.nodes[index]?.id || ''); const targetId = String(definition.nodes[index + 1]?.id || ''); if (!sourceId || !targetId) return; if (Array.isArray(definition.edges) && definition.edges.length) { definition.edges = definition.edges.filter(edge => !(edge.source === sourceId && edge.target === targetId)); setDefinition(definition); ElMessage.success('节点关联已解除'); return; } ElMessage.info('单路线按卡片顺序执行，当前关联由节点顺序维护'); } catch (error) { showError(error); } }
function removeSelectedNode() { if (!selectedNodeId.value) return; const removedId = selectedNodeId.value; const definition = readDefinition(); const index = definition.nodes.findIndex((node) => node.id === removedId); definition.nodes = definition.nodes.filter((node) => node.id !== removedId); if (Array.isArray(definition.edges)) definition.edges = definition.edges.filter((edge) => edge.source !== removedId && edge.target !== removedId); selectedNodeId.value = String(definition.nodes[Math.min(index, definition.nodes.length - 1)]?.id || ''); if (apiEditingNodeId.value === removedId) apiEditingNodeId.value = ''; setDefinition(definition); }
function applySelectedConfig() { if (!selectedNode.value) return; try { const config = JSON.parse(selectedConfigText.value) as unknown; if (!config || typeof config !== 'object' || Array.isArray(config)) throw new Error('节点配置必须是 JSON 对象'); const definition = readDefinition(); const node = definition.nodes.find((item) => item.id === selectedNodeId.value); if (node) { node.config = config; setDefinition(definition); ElMessage.success('节点配置已应用'); } } catch (error) { showError(error); } }
function formatInput() { try { form.input = JSON.stringify(JSON.parse(form.input), null, 2); } catch { showError(new Error('运行入参不是有效 JSON')); } }
function selectedConfigValue(key: string, fallback: unknown) { try { return JSON.parse(selectedConfigText.value)?.[key] ?? fallback; } catch { return fallback; } }
function updateSelectedConfig(key: string, value: unknown) { try { const config = JSON.parse(selectedConfigText.value); config[key] = value; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function updateCodeArray(key: 'inputs' | 'outputs', index: number, field: string, value: unknown) { try { const config = JSON.parse(selectedConfigText.value); const list = Array.isArray(config[key]) ? config[key] : []; if (!list[index]) return; list[index][field] = value; config[key] = list; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function updateCodeInput(index: number, field: string, value: unknown) { updateCodeArray('inputs', index, field, value); }
function updateCodeOutput(index: number, field: string, value: unknown) { updateCodeArray('outputs', index, field, value); }
function updateApiArray(key: 'inputs' | 'outputs', index: number, field: string, value: unknown) { try { const config = JSON.parse(selectedConfigText.value); const list = Array.isArray(config[key]) ? config[key] : []; if (!list[index]) return; list[index][field] = value; config[key] = list; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function updateApiInput(index: number, field: string, value: unknown) { updateApiArray('inputs', index, field, value); }
function updateApiOutput(index: number, field: string, value: unknown) { updateApiArray('outputs', index, field, value); }
function addApiInput() { try { const config = JSON.parse(selectedConfigText.value); config.inputs = [...(Array.isArray(config.inputs) ? config.inputs : []), { name: `param${apiInputs.value.length + 1}`, mode: 'reference', reference: '${vars.value}', location: 'query' }]; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function removeApiInput(index: number) { try { const config = JSON.parse(selectedConfigText.value); config.inputs = (Array.isArray(config.inputs) ? config.inputs : []).filter((_: unknown, itemIndex: number) => itemIndex !== index); selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function addApiOutput() { try { const index = apiOutputs.value.length + 1; const config = JSON.parse(selectedConfigText.value); config.outputs = [...(Array.isArray(config.outputs) ? config.outputs : []), { name: `response${index}`, path: '$', assign: `vars.response${index}` }]; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function removeApiOutput(index: number) { try { const config = JSON.parse(selectedConfigText.value); config.outputs = (Array.isArray(config.outputs) ? config.outputs : []).filter((_: unknown, itemIndex: number) => itemIndex !== index); selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function chooseApiOperation(value: string) { const [sourceId, method, ...pathParts] = String(value).split('|'); const path = pathParts.join('|'); const operation = operations.value.find(item => item.sourceId === Number(sourceId) && item.method === method && item.path === path); if (!operation) return; updateSelectedConfig('sourceId', operation.sourceId); updateSelectedConfig('method', operation.method); updateSelectedConfig('path', operation.path); updateSelectedConfig('summary', operation.summary || ''); }
function addCodeInput() { try { const config = JSON.parse(selectedConfigText.value); config.inputs = [...(Array.isArray(config.inputs) ? config.inputs : []), { name: `value${codeInputs.value.length + 1}`, reference: '${input.value}', type: 'any' }]; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function removeCodeInput(index: number) { try { const config = JSON.parse(selectedConfigText.value); config.inputs = (Array.isArray(config.inputs) ? config.inputs : []).filter((_: unknown, itemIndex: number) => itemIndex !== index); selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function addCodeOutput() { try { const config = JSON.parse(selectedConfigText.value); config.outputs = [...(Array.isArray(config.outputs) ? config.outputs : []), { name: `result${codeOutputs.value.length + 1}`, type: 'any' }]; selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function removeCodeOutput(index: number) { try { const config = JSON.parse(selectedConfigText.value); config.outputs = (Array.isArray(config.outputs) ? config.outputs : []).filter((_: unknown, itemIndex: number) => itemIndex !== index); selectedConfigText.value = JSON.stringify(config, null, 2); } catch (error) { showError(error); } }
function resetCodeTemplate() { updateSelectedConfig('code', defaultCodeTemplate); }
function duplicateNode(nodeId: string) { try { const definition = readDefinition(); const source = definition.nodes.find(node => String(node.id) === nodeId); if (!source) return; let suffix = definition.nodes.length + 1; const base = `${String(source.id)}-copy`; while (definition.nodes.some(node => String(node.id) === `${base}-${suffix}`)) suffix += 1; const copy = JSON.parse(JSON.stringify(source)); copy.id = `${base}-${suffix}`; definition.nodes.splice(definition.nodes.indexOf(source) + 1, 0, copy); setDefinition(definition); selectedNodeId.value = String(copy.id); } catch (error) { showError(error); } }
function nodeSummary(node: Node) { const source = parsedNodes.value.find(item => item.id === node.id); const config = source?.config as Record<string, unknown> | undefined; if (!config) return '等待配置'; if (node.data.type === 'API_REQUEST') return `${String(config.method || 'GET')} ${String(config.path || '/')} · ${Array.isArray(config.inputs) ? config.inputs.length : 0} 个入参 · ${Array.isArray(config.outputs) ? config.outputs.length : 0} 个出参`; if (node.data.type === 'SET_VARIABLE') return `写入 vars.${String(config.name || 'value')}`; if (node.data.type === 'DATA_TRANSFORM') return `转换并写入 ${String(config.assign || 'vars.result')}`; if (node.data.type === 'TOOL') return '调用认证器参数方案'; if (node.data.type === 'CODE_RUN') return `JavaScript · ${Array.isArray(config.inputs) ? config.inputs.length : 0} 个输入 · ${Array.isArray(config.outputs) ? config.outputs.length : 0} 个输出`; if (node.data.type === 'ASSERT') return `校验 ${String(config.left || '输入值')}`; return '点击查看节点配置'; }

onMounted(async () => { try { [project.value, sources.value, operations.value, toolProfiles.value, toolPlugins.value] = await Promise.all([api.getProject(id), api.listSources(id), api.listOperations(id), api.listToolProfiles(), api.listToolPlugins()]); await Promise.all([loadFlows(), loadWorkspaceVariables()]); } catch (error) { showError(error); } });
async function loadFlows() { flows.value = await api.listFlows(id); if (selected.value) { const next = flows.value.find((flow) => flow.id === selected.value?.id); if (next) selected.value = next; } }
function selectFlow(flow: ApiFlow) { selected.value = flow; selectedNodeId.value = ''; apiEditingNodeId.value = ''; selectedConfigText.value = '{}'; resetSequenceViewport(); scheduleGraphFit(); form.name = flow.name; form.description = flow.description || ''; try { form.definition = JSON.stringify(graphifyDefinition(JSON.parse(flow.definitionJson)), null, 2); } catch { form.definition = JSON.stringify(emptyDefinition, null, 2); } result.value = undefined; message.value = ''; void loadWorkspaceVariables(); void loadRuns(); }
function newFlow() { selected.value = undefined; selectedNodeId.value = ''; apiEditingNodeId.value = ''; selectedConfigText.value = '{}'; resetSequenceViewport(); scheduleGraphFit(); form.name = ''; form.description = ''; form.definition = JSON.stringify(emptyDefinition, null, 2); form.input = JSON.stringify({ message: 'hello from workbench' }, null, 2); result.value = undefined; runs.value = []; message.value = ''; }
function openCreateRouteDialog() { routeDialogMode.value = 'create'; routeEditingFlowId.value = undefined; routeDialogDefinition.value = null; routeDraft.name = ''; routeDraft.description = ''; routeDialogVisible.value = true; }
function findKnowledgeOperation(method: string, path: string) {
  const normalized = path.replace(/\/$/, '');
  return operations.value.find((operation) => operation.method === method && operation.path.replace(/\/$/, '') === normalized)
    || operations.value.find((operation) => operation.method === method && operation.path.endsWith(normalized));
}
function knowledgeOperationConfig(operation: ApiOperation | undefined, fallbackMethod: string, fallbackPath: string) {
  const sourceId = operation?.sourceId ?? sources.value.find((source) => source.enabled)?.id ?? 0;
  return { sourceId, method: operation?.method || fallbackMethod, path: operation?.path || fallbackPath, summary: operation?.summary || '', beforeCode: defaultBeforeCode, afterCode: defaultAfterCode };
}
function knowledgeEditDefinition() {
  const query = findKnowledgeOperation('POST', '/knowledge-center/knowledge-base/page');
  const edit = findKnowledgeOperation('POST', '/knowledge-center/knowledge-base/update');
  const detail = findKnowledgeOperation('POST', '/knowledge-center/knowledge-base/detail');
  const queryConfig = knowledgeOperationConfig(query, 'POST', '/knowledge-center/knowledge-base/page');
  const editConfig = knowledgeOperationConfig(edit, 'POST', '/knowledge-center/knowledge-base/update');
  const detailConfig = knowledgeOperationConfig(detail, 'POST', '/knowledge-center/knowledge-base/detail');
  const queryInputs = [
    { name: 'pageNum', mode: 'fixed', value: 1, location: 'body' },
    { name: 'pageSize', mode: 'fixed', value: 20, location: 'body' }
  ];
  const editInputs = [
    { name: 'id', mode: 'reference', reference: '${vars.selectedKnowledgeBaseId}', location: 'body' },
    { name: 'name', mode: 'reference', reference: '${input.name}', location: 'body' },
    { name: 'description', mode: 'reference', reference: '${input.description}', location: 'body' }
  ];
  const detailInputs = [{ name: 'id', mode: 'reference', reference: '${vars.selectedKnowledgeBaseId}', location: 'body' }];
  return {
    version: 1,
    executionMode: 'graph',
    workspaceMemory: true,
    nodes: [
      { id: 'query-before', type: 'API_REQUEST', position: { x: 120, y: 60 }, config: { ...queryConfig, inputs: queryInputs, outputs: [
        // API_REQUEST wraps the HTTP result as { status, headers, body }.
        // The knowledge-center page response is { code, data: { data: [] } },
        // therefore body.data.data is intentional: body -> envelope.data -> page.data.
        { name: 'selectedKnowledgeBaseId', path: 'body.data.data.0.id', assign: 'vars.selectedKnowledgeBaseId', description: '从 body.data.data 分页数组中选中第一条知识库的 id' },
        { name: 'selectedKnowledgeBase', path: 'body.data.data.0', assign: 'vars.selectedKnowledgeBase', description: '保留 body.data.data 分页数组中的第一条知识库' },
        { name: 'queryBefore', path: 'body', assign: 'vars.queryBefore', description: '保留查询接口的完整业务响应体；不混入 HTTP 状态和 headers' },
        { name: 'queryBeforeHttp', path: '$', assign: 'vars.queryBeforeHttp', description: '保留完整 HTTP 回包包装，包含 status、headers、body' }
      ] } },
      { id: 'edit-record', type: 'API_REQUEST', position: { x: 120, y: 560 }, config: { ...editConfig, inputs: editInputs, outputs: [
        { name: 'editResponse', path: 'body', assign: 'vars.editResponse', description: '保留编辑接口的完整业务响应体' },
        { name: 'editHttpResponse', path: '$', assign: 'vars.editHttpResponse', description: '保留编辑接口完整 HTTP 回包包装' }
      ] } },
      { id: 'query-after', type: 'API_REQUEST', position: { x: 120, y: 1060 }, config: { ...detailConfig, inputs: detailInputs, outputs: [
        { name: 'afterQuery', path: 'body', assign: 'vars.afterQuery', description: '保留复查接口的完整业务响应体' },
        { name: 'afterHttpResponse', path: '$', assign: 'vars.afterHttpResponse', description: '保留复查接口完整 HTTP 回包包装' },
        { name: 'afterKnowledgeBase', path: 'body.data', assign: 'vars.afterKnowledgeBase', description: '从复查响应的 body.data 提取编辑后的知识库对象' }
      ] } },
    ],
    edges: [
      { id: 'edge-query-before-edit', source: 'query-before', target: 'edit-record' },
      { id: 'edge-edit-query-after', source: 'edit-record', target: 'query-after' }
    ]
  };
}
async function createKnowledgeEditFlow() {
  const name = '知识库编辑业务流程';
  const description = '先查询知识库，选中第一条记录编辑，再次查询确认编辑结果。';
  knowledgeFlowCreating.value = true;
  try {
    const existing = flows.value.find((flow) => flow.name === name);
    if (existing) {
      selectFlow(existing);
      ElMessage.info('已打开已有的知识库编辑流程');
      return;
    }
    const flow = await api.createFlow(id, { name, description, definition: knowledgeEditDefinition() });
    await loadFlows();
    selectFlow(flows.value.find((item) => item.id === flow.id) || flow);
    form.input = JSON.stringify({ name: '示例知识库', description: '请填写需要保存的描述' }, null, 2);
    ElMessage.success('知识库编辑流程已创建');
  } catch (error) {
    showError(error);
  } finally {
    knowledgeFlowCreating.value = false;
  }
}
function editFlow(flow: ApiFlow) { selectFlow(flow); routeDialogMode.value = 'edit'; routeEditingFlowId.value = flow.id; routeDraft.name = flow.name; routeDraft.description = flow.description || ''; routeDialogVisible.value = true; }
async function saveRouteDialog() {
  const name = routeDraft.name.trim();
  if (!name) { ElMessage.warning('请输入路线名称'); return; }
  routeDialogSaving.value = true;
  try {
    if (routeDialogMode.value === 'create') {
      const flow = await api.createFlow(id, { name, description: routeDraft.description.trim(), definition: graphifyDefinition(routeDialogDefinition.value ?? emptyDefinition) });
      await loadFlows();
      selectFlow(flows.value.find((item) => item.id === flow.id) || flow);
      ElMessage.success('路线已添加到左侧列表');
    } else if (routeEditingFlowId.value) {
      const definition = JSON.parse(form.definition) as unknown;
      const flow = await api.updateFlow(id, routeEditingFlowId.value, { name, description: routeDraft.description.trim(), definition });
      await loadFlows();
      selectFlow(flows.value.find((item) => item.id === flow.id) || flow);
      ElMessage.success('路线信息已保存');
    }
    routeDialogVisible.value = false;
  } catch (error) { showError(error); }
  finally { routeDialogSaving.value = false; }
}
function parseForm() { const name = form.name.trim(); if (!name) throw new Error('请输入路线名称'); const definition = graphifyDefinition(JSON.parse(form.definition)); form.definition = JSON.stringify(definition, null, 2); return { name, description: form.description.trim(), definition }; }
async function save() { try { const payload = parseForm(); const flow = selected.value ? await api.updateFlow(id, selected.value.id, payload) : await api.createFlow(id, payload); await loadFlows(); selectFlow(flows.value.find((item) => item.id === flow.id) || flow); ElMessage.success('路线已保存'); } catch (error) { showError(error); } }
async function validate() { if (!selected.value) { await save(); if (!selected.value) return; } validating.value = true; try { const flow = await api.updateFlow(id, selected.value.id, parseForm()); selected.value = flow; const response = await api.validateFlow(Number(id), flow.id); messageType.value = response.valid ? 'success' : 'error'; message.value = response.valid ? '路线校验通过，可以运行' : response.errors.join('；'); } catch (error) { showError(error); } finally { validating.value = false; } }
async function saveAndRun() { running.value = true; try { let input: unknown; try { input = JSON.parse(form.input); } catch { throw new Error('运行入参不是有效 JSON'); } const payload = parseForm(); const flow = selected.value ? await api.updateFlow(id, selected.value.id, payload) : await api.createFlow(id, payload); selected.value = flow; await loadFlows(); const runResult = await api.runFlow(Number(id), flow.id, input); result.value = runResult; await Promise.all([loadRuns(), loadWorkspaceVariables()]); messageType.value = runResult.run.status === 'PASSED' ? 'success' : 'error'; message.value = runResult.run.error || `执行完成：${runResult.run.status}`; } catch (error) { showError(error); } finally { running.value = false; } }
function removeFlow(flow?: ApiFlow) {
  const target = flow || selected.value;
  if (!target || deleteFlowPending.value) return;
  deleteFlowTarget.value = target;
  deleteFlowDialogVisible.value = true;
  void nextTick(() => deleteFlowDialogRef.value?.focus());
}
function closeDeleteFlowDialog() {
  if (deleteFlowPending.value) return;
  deleteFlowDialogVisible.value = false;
  deleteFlowTarget.value = undefined;
}
async function confirmDeleteFlow() {
  const target = deleteFlowTarget.value;
  if (!target || deleteFlowPending.value) return;
  deleteFlowPending.value = true;
  try {
    const deletingSelected = selected.value?.id === target.id;
    await api.deleteFlow(id, target.id);
    deleteFlowDialogVisible.value = false;
    deleteFlowTarget.value = undefined;
    if (deletingSelected) newFlow();
    await loadFlows();
    ElMessage.success('路线已删除');
  } catch (error) {
    showError(error);
  } finally {
    deleteFlowPending.value = false;
  }
}
async function loadRuns() { if (selected.value) runs.value = await api.listFlowRuns(Number(id), selected.value.id); }
async function loadWorkspaceVariables() { workspaceVariables.value = await api.listFlowWorkspaceVariables(Number(id)); }
async function clearWorkspaceVariables() { try { await ElMessageBox.confirm('确定清空当前项目保存的工作区变量吗？', '清空变量', { type: 'warning' }); await api.clearFlowWorkspaceVariables(Number(id)); await loadWorkspaceVariables(); ElMessage.success('工作区变量已清空'); } catch (error) { if (error !== 'cancel' && error !== 'close') showError(error); } }
async function openRun(run: FlowRun) { try { result.value = await api.getFlowRun(Number(id), run.id); } catch (error) { showError(error); } }
function prettyNode(node: Record<string, unknown>) { return JSON.stringify(node, null, 2); }
function prettyValue(value: unknown) { if (typeof value === 'string') return value; try { return JSON.stringify(value, null, 2); } catch { return String(value); } }
function workspaceValueType(value: unknown) { if (value === null) return 'null'; if (Array.isArray(value)) return 'array'; return typeof value; }
function nodeResult(nodeId: string): Record<string, unknown> | undefined { return result.value?.nodes.find((node) => node.nodeId === nodeId) as Record<string, unknown> | undefined; }
function responseValueForNode(nodeId: string): unknown {
  const node = nodeResult(nodeId);
  if (!node) return undefined;
  const raw = node.outputJson ?? node.output ?? node.response;
  if (typeof raw === 'string') { try { return JSON.parse(raw); } catch { return raw; } }
  return raw;
}
function responseType(value: unknown): string { if (value === null) return 'null'; if (Array.isArray(value)) return 'array'; return typeof value === 'object' ? 'object' : typeof value; }
function responsePreview(value: unknown): string { if (typeof value === 'string') return value.slice(0, 90); try { const text = JSON.stringify(value); return text.length > 90 ? `${text.slice(0, 87)}…` : text; } catch { return String(value); } }
function collectResponsePaths(value: unknown, path = '$', name = '完整响应', depth = 0, output: ResponsePathCandidate[] = []): ResponsePathCandidate[] {
  output.push({ path, name, type: responseType(value), preview: responsePreview(value) });
  if (depth >= 5 || output.length >= 120 || value === null || typeof value !== 'object') return output;
  if (Array.isArray(value)) value.slice(0, 30).forEach((item, index) => collectResponsePaths(item, `${path}.${index}`, `[${index}]`, depth + 1, output));
  else Object.entries(value as Record<string, unknown>).slice(0, 80).forEach(([key, item]) => collectResponsePaths(item, path === '$' ? key : `${path}.${key}`, key, depth + 1, output));
  return output;
}
function openResponseJsonPicker(nodeId: string) {
  const value = responseValueForNode(nodeId);
  if (value === undefined) { ElMessage.info('请先运行路线，获取这张接口卡片的真实响应'); return; }
  responseJsonNodeId.value = nodeId;
  responseJsonValue.value = value;
  responseJsonPaths.value = collectResponsePaths(value);
  responseJsonDialogVisible.value = true;
}
function chooseResponsePath(candidate: ResponsePathCandidate) {
  const baseName = candidate.path === '$' ? 'response' : candidate.name.replace(/[^\w\u4e00-\u9fff]+/g, '_').replace(/^_+|_+$/g, '') || 'value';
  const existing = apiNodeOutputs(responseJsonNodeId.value);
  const names = new Set(existing.map(item => String(item.name || '')));
  let name = baseName; let suffix = 2;
  while (names.has(name)) name = `${baseName}${suffix++}`;
  mutateApiNodeConfig(responseJsonNodeId.value, config => {
    const outputs = Array.isArray(config.outputs) ? JSON.parse(JSON.stringify(config.outputs)) as Array<Record<string, unknown>> : [];
    outputs.push({ name, path: candidate.path, assign: `vars.${name}`, schemaType: candidate.type });
    config.outputs = outputs;
  });
  responseJsonDialogVisible.value = false;
  ElMessage.success(`已添加出参 ${name}`);
}
function showError(error: unknown) { messageType.value = 'error'; message.value = error instanceof Error ? error.message : String(error); }
watch(selectedNode, (node) => { selectedConfigText.value = JSON.stringify(node?.config ?? {}, null, 2); }, { immediate: true });
</script>

<style scoped>
.flow-page { display: flex; width: 100%; height: 100%; min-width: 0; min-height: 0; flex-direction: column; overflow: hidden; background: #f7f8fc; color: #1f2937; scrollbar-gutter: stable; }
.flow-page.is-embedded { height: 100%; min-height: 0; overflow: hidden; }
.flow-topbar { display: flex; flex: 0 0 62px; min-height: 62px; align-items: center; justify-content: space-between; gap: 20px; border-bottom: 1px solid #e7eaf1; background: #fff; padding: 0 24px; }
.flow-title-block, .flow-title-row, .flow-top-actions, .stage-toolbar-actions, .mode-switch, .canvas-actions, .canvas-footnote, .definition-fields, .history-heading, .rail-card-header { display: flex; align-items: center; }
.flow-title-block { min-width: 0; gap: 11px; }
.flow-back { width: 28px; height: 28px; border: 0; border-radius: 7px; background: transparent; color: #64748b; font-size: 22px; cursor: pointer; }
.flow-back:hover { background: #f1f3f7; color: #5b3fd6; }
.flow-title-icon { display: grid; width: 32px; height: 32px; place-items: center; border-radius: 9px; background: #ece8ff; color: #7055d7; }
.flow-eyebrow, .canvas-kicker, .rail-kicker { color: #8a94a6; font-size: 10px; font-weight: 700; letter-spacing: .08em; text-transform: uppercase; }
.flow-title-row { gap: 9px; }.flow-title-row h1 { margin: 2px 0 0; color: #1f2937; font-size: 17px; font-weight: 700; }.flow-save-state { display: inline-flex; align-items: center; gap: 4px; color: #9aa4b2; font-size: 11px; }.flow-save-state.is-saved { color: #45a36a; }.flow-top-actions { flex-wrap: wrap; justify-content: flex-end; gap: 8px; }.flow-top-actions :deep(.el-button) { display: inline-flex; align-items: center; gap: 6px; }
.flow-workbench { display: grid; min-height: 0; flex: 1 1 0; overflow: hidden; grid-template-columns: 232px minmax(0, 1fr); }
.flow-sidebar { display: flex; min-height: 0; overflow: hidden; flex-direction: column; border-right: 1px solid #e7eaf1; background: #fff; }.flow-sidebar-header { display: flex; align-items: center; justify-content: space-between; padding: 18px 15px 12px; }.flow-sidebar-header > div { display: flex; align-items: center; gap: 7px; }.flow-sidebar-header strong { font-size: 13px; }.flow-sidebar-header span { display: inline-grid; min-width: 19px; height: 19px; place-items: center; border-radius: 5px; background: #f1efff; color: #7357d4; font-size: 11px; }
.icon-button { display: inline-grid; width: 28px; height: 28px; flex: 0 0 auto; place-items: center; border: 0; border-radius: 7px; background: transparent; color: #8a94a6; cursor: pointer; }.icon-button:hover { background: #f1f3f7; color: #5b3fd6; }.new-flow-button, .knowledge-flow-button { display: flex; height: 34px; align-items: center; justify-content: center; gap: 7px; margin: 0 12px 8px; border-radius: 7px; border: 1px solid #d8d0ff; background: #f8f6ff; color: #6549c7; font-size: 12px; font-weight: 600; cursor: pointer; }.new-flow-button:hover, .knowledge-flow-button:hover:not(:disabled) { border-color: #9a84ee; background: #f0ecff; }.knowledge-flow-button { border-color: #c9e8dc; background: #f3fbf7; color: #2e8a68; }.knowledge-flow-button:hover:not(:disabled) { border-color: #7ec9ab; background: #eaf8f1; color: #227353; }.knowledge-flow-button:disabled { cursor: wait; opacity: .65; }
.flow-list { min-height: 0; flex: 1; overflow: auto; padding: 0 8px; scrollbar-gutter: stable; }.flow-list-item { display: flex; width: 100%; min-height: 54px; align-items: center; gap: 7px; border: 0; border-radius: 8px; background: transparent; padding: 9px 8px; text-align: left; cursor: pointer; }.flow-list-item:hover { background: #f8f8fc; }.flow-list-item.active { background: #f0edff; box-shadow: inset 3px 0 #7558dc; }.flow-list-item-icon { display: grid; width: 25px; height: 25px; flex: 0 0 auto; place-items: center; border-radius: 7px; background: #f1f3f8; color: #7d899a; }.flow-list-item.active .flow-list-item-icon { background: #dfd8ff; color: #6549c7; }.flow-list-item-copy { display: grid; min-width: 0; flex: 1; gap: 2px; }.flow-list-item-copy strong, .flow-list-item-copy small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }.flow-list-item-copy strong { color: #344054; font-size: 12px; font-weight: 600; }.flow-list-item-copy small { color: #98a2b3; font-size: 11px; }.flow-list-edit, .flow-list-delete { display: inline-grid; width: 23px; height: 23px; flex: 0 0 auto; place-items: center; border: 0; border-radius: 5px; background: transparent; color: #9aa4b2; cursor: pointer; opacity: 0; }.flow-list-item:hover .flow-list-edit, .flow-list-item.active .flow-list-edit, .flow-list-edit:focus-visible, .flow-list-item:hover .flow-list-delete, .flow-list-item.active .flow-list-delete, .flow-list-delete:focus-visible { opacity: 1; }.flow-list-edit:hover { background: #e8e3ff; color: #6549c7; }.flow-list-delete:hover { background: #fff0f0; color: #c4545e; }.flow-list-chevron { flex: 0 0 auto; color: #b6becb; }.flow-list-empty { display: grid; justify-items: center; gap: 7px; padding: 55px 12px; color: #a0a8b5; text-align: center; }.flow-list-empty span { color: #687386; font-size: 12px; }.flow-list-empty small { font-size: 11px; }
.flow-sidebar-bottom { display: grid; flex: 0 0 auto; gap: 9px; background: #fff; border-top: 1px solid #eef0f5; padding: 13px 13px 15px; }.memory-summary { display: flex; align-items: center; gap: 8px; }.memory-summary-icon { display: grid; width: 27px; height: 27px; place-items: center; border-radius: 7px; background: #edf8f0; color: #3e9c66; }.memory-summary > div:nth-child(2) { display: grid; flex: 1; gap: 2px; }.memory-summary strong { font-size: 11px; }.memory-summary span { color: #97a1af; font-size: 10px; }.status-dot { width: 7px; height: 7px; border-radius: 50%; background: #c5cbd5; }.status-dot.is-ready { background: #3db36b; box-shadow: 0 0 0 3px #e7f7ed; }.status-dot.is-muted { background: #c7ced9; }
.sidebar-link, .text-action { display: inline-flex; align-items: center; gap: 5px; border: 0; background: transparent; color: #738095; font-size: 11px; cursor: pointer; }.sidebar-link:hover, .text-action:hover { color: #6549c7; }.text-action.danger { color: #c35b67; }
.flow-stage { display: flex; min-width: 0; min-height: 0; flex-direction: column; overflow: hidden; padding: 0 22px 0; }.flow-stage-toolbar { display: flex; flex: 0 0 52px; min-height: 52px; align-items: center; justify-content: space-between; gap: 12px; border-bottom: 1px solid #e8ebf1; }.mode-switch { gap: 3px; border: 1px solid #e4e7ef; border-radius: 7px; background: #fff; padding: 3px; }.mode-switch button { display: inline-flex; align-items: center; gap: 6px; border: 0; border-radius: 5px; background: transparent; padding: 6px 10px; color: #8a94a6; font-size: 11px; cursor: pointer; }.mode-switch button.active { background: #ece8ff; color: #6549c7; font-weight: 600; }.stage-toolbar-actions { justify-content: flex-end; gap: 14px; }.memory-toggle { display: inline-flex; align-items: center; gap: 3px; color: #667085; font-size: 11px; }.memory-toggle :deep(.el-checkbox) { margin-right: 1px; }
.flow-message { display: flex; align-items: center; gap: 6px; margin-top: 13px; border: 1px solid #d9e3f2; border-radius: 7px; background: #f4f8ff; padding: 8px 11px; color: #587191; font-size: 12px; }.flow-message.is-success { border-color: #c7e8d2; background: #f2fbf5; color: #368b58; }.flow-message.is-error { border-color: #f0cccc; background: #fff6f6; color: #c34e5b; }
.flow-editor-layout { display: grid; min-width: 0; min-height: 0; flex: 1 1 0; overflow: auto; scrollbar-gutter: stable; grid-template-columns: minmax(480px, 1fr) minmax(300px, 370px); gap: 14px; margin-top: 14px; }.flow-canvas-panel, .rail-card, .flow-definition-card, .history-card { border: 1px solid #e3e7ef; border-radius: 10px; background: #fff; }.flow-canvas-panel { display: flex; min-width: 0; min-height: 420px; flex-direction: column; overflow: hidden; container-type: inline-size; }.canvas-header { display: flex; align-items: flex-start; justify-content: space-between; gap: 14px; border-bottom: 1px solid #eef0f4; padding: 17px 18px 15px; }.canvas-heading { min-width: 0; }.canvas-heading h2 { margin: 0; color: #273247; font-size: 16px; }.canvas-title-line { display: flex; align-items: center; gap: 7px; }.canvas-help-button { display: inline-grid; width: 22px; height: 22px; place-items: center; border: 0; border-radius: 50%; background: #f1efff; color: #7357d4; cursor: pointer; }.canvas-help-button:hover { background: #e5dfff; color: #5d43c1; }.canvas-help-popover { display: grid; gap: 7px; color: #596579; font-size: 11px; line-height: 1.5; }.canvas-help-popover strong { color: #344054; font-size: 12px; }.api-card-help { display: inline-flex; margin-left: 2px; color: #9aa4b2; vertical-align: middle; }.api-card-help:hover { color: #7357d4; }.canvas-heading p { margin: 0; color: #8a94a6; font-size: 11px; line-height: 1.5; }.canvas-actions { flex: 0 0 auto; gap: 7px; }.add-node-select { width: 126px; }
.primary-outline-button, .save-button, .run-button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; border: 1px solid #cfc6ff; border-radius: 7px; background: #f8f6ff; padding: 7px 10px; color: #6549c7; font-size: 11px; font-weight: 600; cursor: pointer; }.primary-outline-button:hover { border-color: #9c86ec; background: #f0ecff; }.primary-outline-button.full-width { width: 100%; }
.flow-graph-canvas { min-width: 0; min-height: 0; flex: 1 1 auto; overflow: auto; background-color: #f7f8fa; background-image: radial-gradient(#a4a4a4 1.5px, transparent 1.5px); background-size: 60px 60px; }.flow-graph-canvas :deep(.vue-flow) { min-width: 100%; min-height: 100%; }.flow-node-card { position: relative; display: grid; width: 224px; min-height: 86px; gap: 4px; border: 1px solid #dce1eb; border-left: 3px solid #aeb8c8; border-radius: 9px; background: #fff; padding: 10px 12px; box-shadow: 0 3px 10px rgba(25, 36, 58, .06); cursor: grab; }.flow-node-card.selected { border-color: #9e8bea; box-shadow: 0 0 0 2px #e7e1ff, 0 5px 15px rgba(69, 52, 142, .1); }.flow-node-card.is-passed { border-left-color: #41ad6d; }.flow-node-card.is-failed { border-left-color: #e36a73; }.flow-node-card.is-skipped { border-left-color: #d99b36; }.node-card-head, .step-title-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }.node-type-pill { display: inline-flex; width: max-content; align-items: center; border-radius: 4px; background: #f0effa; padding: 3px 5px; color: #6e58bd; font-size: 10px; font-weight: 600; }.node-status-dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; background: #bdc5d1; }.node-status-dot.is-passed { background: #42af6e; }.node-status-dot.is-failed { background: #e3646e; }.node-status-dot.is-skipped { background: #d99832; }.flow-node-card strong { overflow: hidden; color: #344054; font-size: 13px; text-overflow: ellipsis; white-space: nowrap; }.flow-node-card small { color: #9aa4b2; font-size: 10px; }.condition-label { position: absolute; bottom: -17px; color: #718096; font-size: 9px; }.condition-true { left: 65px; color: #35a164; }.condition-false { right: 42px; color: #c05c66; }.condition-handle.handle-true { left: 30%; }.condition-handle.handle-false { left: 70%; }
.sequence-zoom-controls { display: inline-flex; height: 28px; align-items: center; border: 1px solid #e1e5ee; border-radius: 7px; background: #fff; overflow: hidden; }.sequence-zoom-controls button { display: grid; width: 28px; height: 100%; place-items: center; border: 0; background: transparent; color: #687386; cursor: pointer; }.sequence-zoom-controls button:hover:not(:disabled) { background: #f1efff; color: #6549c7; }.sequence-zoom-controls button:disabled { color: #c4cad4; cursor: not-allowed; }.sequence-zoom-controls .sequence-zoom-value { width: 48px; border-right: 1px solid #e6e8ef; border-left: 1px solid #e6e8ef; color: #596579; font-size: 10px; font-variant-numeric: tabular-nums; }.sequence-zoom-controls .sequence-zoom-value:hover { background: #faf9ff; color: #6549c7; }
.sequence-canvas { min-height: 0; height: 100%; flex: 1; overflow: auto; background: #fbfcfe; padding: 24px 14%; cursor: grab; touch-action: none; }.sequence-canvas.is-panning { cursor: grabbing; user-select: none; }.sequence-canvas-content { min-height: 100%; padding-right: 128px; transform-origin: center top; will-change: transform; }.route-start, .route-end { color: #8993a3; font-size: 11px; }.route-start { position: relative; display: block; height: 30px; }.route-start .route-marker { margin: 0 auto; }.route-start > span:last-child { position: absolute; top: 6px; left: calc(50% + 16px); }.route-end { display: grid; grid-template-columns: 1fr; justify-items: center; gap: 4px; margin-top: 0; }.route-marker { display: grid; width: 24px; height: 24px; place-items: center; border: 1px solid #cfc6ff; border-radius: 50%; background: #f1edff; color: #7357d4; box-shadow: 0 2px 7px rgba(89, 66, 193, .08); }.route-marker.is-end { border-color: #bfe5cc; background: #f0fbf3; color: #44a96a; box-shadow: 0 2px 7px rgba(45, 152, 89, .08); }.sequence-breakpoint { position: relative; display: grid; min-height: 42px; justify-items: center; gap: 0; }.sequence-breakpoint::after { width: 1px; height: 9px; background: #cad2df; content: ''; }.sequence-connector { width: 1px; height: 10px; margin: 0 auto; background: #cad2df; }.sequence-insert-button { z-index: 1; display: grid; width: 24px; height: 24px; place-items: center; border: 1px solid #d8d0ff; border-radius: 50%; background: #fff; color: #7357d4; box-shadow: 0 2px 7px rgba(89, 66, 193, .12); cursor: pointer; opacity: .82; transition: border-color .15s, background .15s, color .15s, opacity .15s, transform .15s, box-shadow .15s; }.sequence-insert-button:hover, .sequence-insert-button:focus-visible { border-color: #7659d6; background: #f0ecff; color: #5c42c1; box-shadow: 0 4px 12px rgba(89, 66, 193, .2); opacity: 1; outline: none; transform: scale(1.08); }.sequence-step { display: flex; min-height: 82px; align-items: center; gap: 10px; border: 1px solid #dfe4ed; border-left: 3px solid #aeb8c8; border-radius: 10px; background: #fff; padding: 10px 11px 10px 7px; box-shadow: 0 3px 10px rgba(25, 36, 58, .045); cursor: grab; transition: border-color .16s, box-shadow .16s, transform .16s; }.sequence-step:hover { border-color: #b9adf4; box-shadow: 0 5px 16px rgba(70, 53, 145, .09); transform: translateY(-1px); }.sequence-step.selected { border-color: #9e8bea; box-shadow: 0 0 0 2px #e7e1ff; }.sequence-step.is-passed { border-left-color: #41ad6d; }.sequence-step.is-failed { border-left-color: #e36a73; }.sequence-step.is-skipped { border-left-color: #d99b36; }.step-drag { display: grid; align-items: center; color: #b2bbc8; cursor: grab; }.step-index { display: grid; width: 24px; height: 24px; flex: 0 0 auto; place-items: center; border-radius: 7px; background: #f1f3f7; color: #657187; font-size: 11px; font-weight: 700; }.step-main { min-width: 0; flex: 1; }.step-title-row { justify-content: flex-start; }.step-title-row strong { overflow: hidden; color: #344054; font-size: 13px; text-overflow: ellipsis; white-space: nowrap; }.step-main p { overflow: hidden; margin: 4px 0; color: #7e8999; font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }.step-main small { display: inline-flex; align-items: center; gap: 5px; color: #9aa4b2; font-size: 10px; }.step-actions { display: flex; gap: 2px; opacity: 0; transition: opacity .15s; }.sequence-step:hover .step-actions, .sequence-step.selected .step-actions { opacity: 1; }.step-actions button { display: grid; width: 23px; height: 23px; place-items: center; border: 0; border-radius: 5px; background: transparent; color: #8993a3; cursor: pointer; }.step-actions button:hover { background: #f1efff; color: #6549c7; }.step-actions button:disabled { opacity: .3; cursor: not-allowed; }.sequence-empty { display: grid; justify-items: center; gap: 8px; margin: 50px auto; color: #a2abba; text-align: center; }.sequence-empty strong { color: #596579; font-size: 13px; }.sequence-empty span { font-size: 11px; }
.canvas-footnote { justify-content: space-between; gap: 12px; border-top: 1px solid #eef0f4; padding: 10px 16px; color: #98a2b3; font-size: 10px; }.canvas-footnote span { display: inline-flex; align-items: center; gap: 5px; }.canvas-footnote code, .rail-help code { border-radius: 3px; background: #f0effa; padding: 2px 4px; color: #6955b7; font-family: var(--font-mono); }
.flow-rail { display: grid; min-width: 0; min-height: 0; align-content: start; overflow-x: hidden; overflow-y: auto; padding-right: 4px; grid-template-rows: minmax(260px, auto) minmax(240px, auto) minmax(190px, auto) auto; gap: 12px; }.rail-card { min-height: 0; overflow: hidden; padding: 14px; }.rail-input-card, .rail-output-card { display: flex; flex-direction: column; }.rail-card-header { justify-content: space-between; gap: 10px; }.rail-card-header h3 { margin: 3px 0 0; color: #344054; font-size: 13px; }.rail-help { margin: 8px 0; color: #98a2b3; font-size: 10px; line-height: 1.45; }.rail-json-input { min-height: 0; flex: 1; }.rail-json-input :deep(.el-textarea__inner) { height: 100%; min-height: 135px; resize: none; background: #fbfcfe; font-family: var(--font-mono); font-size: 11px; line-height: 1.5; }.rail-actions { display: flex; justify-content: flex-end; margin-top: 9px; }.run-button { border-color: #5d45c8; background: #6549c7; color: #fff; }.run-button:hover { border-color: #5438b2; background: #5438b2; }.run-button:disabled { opacity: .55; cursor: not-allowed; }.rail-output-card { padding-bottom: 10px; }.rail-json-output { min-height: 0; flex: 1; overflow: auto; margin: 10px 0 0; border: 1px solid #edf0f5; border-radius: 7px; background: #fbfcfe; padding: 10px; color: #344054; font-family: var(--font-mono); font-size: 10px; line-height: 1.55; white-space: pre-wrap; overflow-wrap: anywhere; }.rail-error { display: flex; align-items: flex-start; gap: 5px; margin-top: 9px; border-radius: 6px; background: #fff3f3; padding: 7px 8px; color: #c4545e; font-size: 10px; line-height: 1.4; }.rail-empty { display: grid; flex: 1; align-content: center; justify-items: center; gap: 8px; color: #a3adbb; font-size: 11px; }.rail-history-card { max-height: 260px; overflow: auto; }.rail-history-card summary { display: flex; align-items: center; justify-content: space-between; cursor: pointer; list-style: none; }.rail-history-card summary::-webkit-details-marker { display: none; }.rail-history-card summary > span { display: inline-flex; align-items: center; gap: 6px; color: #526175; font-size: 11px; font-weight: 600; }.rail-history-card summary em { border-radius: 4px; background: #f1efff; padding: 2px 5px; color: #7357d4; font-size: 10px; font-style: normal; }.rail-history-table { margin-top: 10px; overflow: auto; }.rail-history-table :deep(.el-table) { font-size: 10px; }.rail-history-empty { padding: 18px 0 3px; color: #a2abba; font-size: 11px; text-align: center; }.rail-node-card { max-height: 340px; overflow: auto; }.rail-node-card summary { display: flex; align-items: center; justify-content: space-between; cursor: pointer; list-style: none; }.rail-node-card summary::-webkit-details-marker { display: none; }.rail-node-card summary > span { display: inline-flex; align-items: center; gap: 6px; color: #526175; font-size: 11px; font-weight: 600; }.node-inspector-body { display: grid; gap: 8px; margin-top: 12px; }.node-inspector-body :deep(.el-textarea__inner) { font-family: var(--font-mono); font-size: 10px; }.friendly-fields { display: grid; gap: 7px; border-bottom: 1px solid #edf0f5; padding-bottom: 9px; }.friendly-fields label { display: grid; grid-template-columns: 58px minmax(0, 1fr); align-items: center; gap: 7px; }.friendly-fields label > span { color: #778397; font-size: 10px; }.inspector-note { margin: 0; color: #8b95a5; font-size: 10px; }.inspector-empty { padding: 12px 0 0; color: #a2abba; font-size: 11px; }
.flow-definition-card, .history-card { margin-top: 14px; padding: 14px 16px; }.definition-heading, .history-heading { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 10px; }.definition-heading h3, .history-heading h3 { margin: 3px 0 0; font-size: 13px; }.definition-heading > span { color: #9aa4b2; font-size: 10px; }.definition-fields { gap: 8px; }.definition-fields :deep(.el-input) { flex: 1; }.save-button { flex: 0 0 auto; border-color: #5d45c8; background: #6549c7; color: #fff; }.save-button:hover { background: #5438b2; }.history-card { padding-bottom: 0; }.history-heading { margin-bottom: 12px; }.history-card :deep(.el-table) { border-top: 1px solid #edf0f5; }.graph-error { display: flex; align-items: center; gap: 6px; margin: 14px; border: 1px solid #f0cccc; border-radius: 7px; background: #fff6f6; padding: 9px 11px; color: #c4545e; font-size: 11px; }
.route-dialog-copy { margin-bottom: 16px; color: #7d899a; font-size: 12px; line-height: 1.5; }.route-dialog-form { display: grid; gap: 15px; }.route-dialog-form label { display: grid; gap: 6px; }.route-dialog-form label > span { color: #526175; font-size: 12px; font-weight: 600; }.route-dialog-form em { color: #e35d67; font-style: normal; }.route-dialog-form :deep(textarea) { resize: vertical; }.flow-page::-webkit-scrollbar, .flow-list::-webkit-scrollbar { width: 10px; height: 10px; }.flow-page::-webkit-scrollbar-track, .flow-list::-webkit-scrollbar-track { background: #f1f3f7; }.flow-page::-webkit-scrollbar-thumb, .flow-list::-webkit-scrollbar-thumb { border: 2px solid #f1f3f7; border-radius: 8px; background: #c5ccda; }.flow-page::-webkit-scrollbar-thumb:hover, .flow-list::-webkit-scrollbar-thumb:hover { background: #a9b3c4; }
@media (max-width: 1180px) { .flow-workbench { grid-template-columns: minmax(190px, 205px) minmax(0, 1fr); }.flow-editor-layout { grid-template-columns: minmax(360px, 1fr) minmax(280px, 320px); }.sequence-canvas { padding-right: 8%; padding-left: 8%; } }
@media (max-width: 900px) { .flow-page.is-embedded { overflow: hidden; }.flow-topbar { flex: 0 0 auto; align-items: flex-start; flex-direction: column; padding: 12px 16px; }.flow-top-actions { width: 100%; justify-content: flex-start; }.flow-workbench { grid-template-columns: 1fr; overflow: auto; }.flow-sidebar { min-height: 190px; max-height: 35vh; border-right: 0; border-bottom: 1px solid #e7eaf1; }.flow-sidebar-bottom { display: grid; }.flow-stage { min-height: 640px; overflow: visible; padding: 0 12px; }.flow-editor-layout { grid-template-columns: 1fr; overflow: auto; }.flow-rail { min-height: 740px; }.canvas-header { flex-direction: column; }.canvas-actions { width: 100%; }.add-node-select { flex: 1; }.definition-fields { align-items: stretch; flex-direction: column; }.save-button { min-height: 34px; }.stage-toolbar-actions { flex-wrap: wrap; justify-content: flex-end; } }
@media (prefers-reduced-motion: reduce) { .sequence-step { transition: none; } }
.code-card-editor { display: grid; gap: 12px; }.code-card-section { display: grid; gap: 7px; }.code-card-section-title { display: flex; align-items: center; gap: 7px; color: #344054; font-size: 12px; font-weight: 650; }.code-card-section-title small { color: #98a2b3; font-size: 10px; font-weight: 400; }.section-rule { width: 3px; height: 17px; border-radius: 3px; background: #5678f5; }.code-add-button, .code-reset-button { margin-left: auto; border: 0; background: transparent; color: #5474e9; font-size: 10px; cursor: pointer; }.code-add-button:hover, .code-reset-button:hover { color: #3457db; }.code-input-head, .code-output-head { display: grid; grid-template-columns: 1fr 1.35fr .82fr 21px; gap: 6px; padding: 0 7px; color: #8b95a5; font-size: 9px; }.code-output-head { grid-template-columns: 1fr .82fr 21px; }.code-input-row, .code-output-row { display: grid; grid-template-columns: 1fr 1.35fr .82fr 21px; align-items: center; gap: 6px; }.code-output-row { grid-template-columns: 1fr .82fr 21px; }.code-input-row :deep(.el-input__wrapper), .code-output-row :deep(.el-input__wrapper), .code-input-row :deep(.el-select__wrapper), .code-output-row :deep(.el-select__wrapper) { min-height: 29px; padding: 0 7px; font-size: 10px; }.code-remove-button { display: grid; width: 21px; height: 26px; place-items: center; border: 0; border-radius: 5px; background: transparent; color: #9aa4b2; cursor: pointer; }.code-remove-button:hover { background: #fff0f0; color: #ce5d66; }.code-card-empty { border: 1px dashed #e5e8ef; border-radius: 6px; padding: 8px; color: #a2abba; font-size: 10px; text-align: center; }.code-card-script { display: grid; gap: 7px; border-top: 1px solid #edf0f5; padding-top: 10px; }.code-script-toolbar { display: flex; align-items: center; gap: 8px; }.code-script-toolbar :deep(.el-select) { width: 112px; }.code-script-toolbar :deep(.el-select__wrapper) { min-height: 29px; font-size: 10px; }.code-runtime-note { color: #8b95a5; font-size: 9px; }.code-textarea :deep(.el-textarea__inner) { min-height: 180px; resize: vertical; border-color: #e2e7ef; background: #fbfcfe; color: #26354d; font-family: var(--font-mono); font-size: 11px; line-height: 1.55; }.code-output-section { border-top: 1px solid #edf0f5; padding-top: 11px; }.code-catch-toggle { display: grid; grid-template-columns: auto auto 1fr; align-items: center; gap: 7px; margin-top: 3px; color: #526175; font-size: 10px; }.code-catch-toggle small { color: #98a2b3; font-size: 9px; }.code-card-response { display: flex; align-items: center; gap: 8px; color: #526175; font-size: 10px; }.code-card-response code { border: 1px solid #e2e7ef; border-radius: 5px; background: #f7f8fb; padding: 3px 7px; color: #6e58bd; font-family: var(--font-mono); font-size: 9px; }
.sequence-step.is-code-run { display: block; width: min(720px, 100%); min-height: 0; padding: 0; border-left: 3px solid #5b7df4; background: #fff; }.sequence-step.is-code-run .step-actions { position: absolute; top: 10px; right: -93px; }.code-run-card { overflow: hidden; border-radius: 8px; background: #fff; }.code-run-card-header { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; padding: 17px 18px 12px; background: linear-gradient(105deg, #eefcf9 0%, #fff 62%); }.code-run-card-title { display: flex; align-items: flex-start; gap: 10px; }.code-run-card-title strong { display: block; color: #24344d; font-size: 16px; }.code-run-card-title small { display: block; margin-top: 6px; color: #6e7c91; font-size: 11px; }.code-run-icon { display: grid; width: 29px; height: 29px; place-items: center; border-radius: 8px; background: #65d6bd; color: #fff; }.code-run-card-menu { display: flex; align-items: center; gap: 6px; }.code-run-card-menu button { border: 0; background: transparent; color: #738095; font-size: 16px; cursor: pointer; }.code-run-card-menu button:hover { color: #4b6fe9; }.code-run-card-section { margin: 0 14px; border: 1px solid #edf0f5; border-radius: 8px; padding: 12px; }.code-run-card-section-title { display: flex; align-items: center; gap: 7px; margin-bottom: 10px; color: #344054; font-size: 13px; font-weight: 650; }.code-run-card-section-title small { color: #98a2b3; font-size: 10px; font-weight: 400; }.code-run-rule { width: 3px; height: 18px; border-radius: 3px; background: #5678f5; }.code-run-input-head, .code-run-input-row { display: grid; grid-template-columns: 1fr 1.7fr .72fr; align-items: center; gap: 8px; }.code-run-input-head, .code-run-output-head { padding: 0 9px 5px; color: #8b95a5; font-size: 10px; }.code-run-input-row { min-height: 36px; border: 1px solid #e7ebf2; border-radius: 7px; margin-top: 6px; padding: 0 9px; color: #3f4f66; font-size: 12px; }.code-run-reference { overflow: hidden; color: #607087; text-overflow: ellipsis; white-space: nowrap; }.code-run-type { color: #536ea8; font-size: 11px; }.code-run-card-empty { padding: 9px; color: #9aa4b2; font-size: 11px; text-align: center; }.code-run-script { margin: 12px 14px; border: 1px solid #edf0f5; border-radius: 8px; overflow: hidden; }.code-run-script-toolbar { display: flex; align-items: center; gap: 8px; border-bottom: 1px solid #edf0f5; background: #fbfcfe; padding: 8px 12px; color: #5d70a8; font-size: 11px; font-weight: 600; }.code-run-script-toolbar small { color: #98a2b3; font-size: 10px; font-weight: 400; }.code-run-script-toolbar button { margin-left: auto; border: 0; background: transparent; color: #5474e9; font-size: 10px; cursor: pointer; }.code-run-script pre { max-height: 188px; overflow: hidden; margin: 0; background: #fbfcfe; padding: 13px 17px; color: #26354d; font-family: var(--font-mono); font-size: 12px; line-height: 1.6; white-space: pre-wrap; }.code-run-output-section { margin-top: 0; }.code-run-output-head, .code-run-output-row { display: grid; grid-template-columns: 1fr .72fr; align-items: center; gap: 8px; }.code-run-output-row { min-height: 35px; border: 1px solid #e7ebf2; border-radius: 7px; margin-top: 6px; padding: 0 9px; color: #3f4f66; font-size: 12px; }.code-run-catch { display: flex; align-items: center; gap: 8px; margin-top: 12px; color: #536175; font-size: 11px; }.code-run-catch small { color: #98a2b3; font-size: 10px; }.code-run-switch { width: 30px; height: 17px; border-radius: 10px; background: #e4e8ef; }.code-run-switch.active { background: #5678f5; }.code-run-switch::after { display: block; width: 13px; height: 13px; margin: 2px; border-radius: 50%; background: #fff; content: ''; transition: transform .15s; }.code-run-switch.active::after { transform: translateX(13px); }.code-run-response { display: flex; align-items: center; gap: 8px; padding: 12px 18px 15px; color: #627188; font-size: 11px; }.code-run-response code { border: 1px solid #e2e7ef; border-radius: 5px; background: #f7f8fb; padding: 3px 7px; color: #6e58bd; font-family: var(--font-mono); font-size: 10px; }
.api-task-card { overflow: hidden; border-radius: 8px; background: #fff; }.sequence-step.is-api-request .step-actions { display: none; }.sequence-step.is-api-request { display: block; width: min(720px, 100%); min-height: 0; padding: 0; border-left: 3px solid #5678f5; background: #fff; }.sequence-step.is-code-run { display: block; width: min(720px, 100%); min-height: 0; padding: 0; border-left: 3px solid #5b7df4; background: #fff; }.api-task-card-header { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; padding: 17px 18px 12px; background: linear-gradient(105deg, #eef3ff 0%, #fff 62%); }.api-task-card-title { display: flex; align-items: flex-start; gap: 10px; }.api-task-card-title strong { display: block; color: #24344d; font-size: 16px; }.api-task-card-title small { display: block; margin-top: 6px; color: #6e7c91; font-size: 11px; }.api-task-icon { display: grid; width: 29px; height: 29px; place-items: center; border-radius: 8px; background: #5678f5; color: #fff; }.api-task-card-menu { display: flex; align-items: center; gap: 4px; }.api-task-card-menu button { display: grid; width: 25px; height: 25px; place-items: center; border: 0; border-radius: 5px; background: transparent; color: #738095; cursor: pointer; }.api-task-card-menu button:hover:not(:disabled) { background: #e9edff; color: #4b6fe9; }.api-task-card-menu button:disabled { color: #c5cbd5; cursor: not-allowed; }.api-task-card-section { margin: 0 14px 10px; border: 1px solid #edf0f5; border-radius: 8px; padding: 12px; }.api-task-card-section-title { display: flex; align-items: center; gap: 7px; margin-bottom: 10px; color: #344054; font-size: 13px; font-weight: 650; }.api-task-card-section-title small { color: #98a2b3; font-size: 10px; font-weight: 400; }.api-task-rule { width: 3px; height: 18px; border-radius: 3px; background: #5678f5; }.api-task-operation { display: flex; align-items: center; gap: 10px; border: 1px solid #e7ebf2; border-radius: 7px; padding: 9px 10px; color: #3f4f66; font-family: var(--font-mono); font-size: 12px; }.api-task-operation small { margin-left: auto; color: #8b95a5; font-family: inherit; font-size: 10px; }.api-method { color: #3f79d8; font-weight: 700; }.api-task-input-head, .api-task-input-row { display: grid; grid-template-columns: 1fr 1.7fr .75fr; align-items: center; gap: 8px; }.api-task-input-head, .api-task-output-head { padding: 0 9px 5px; color: #8b95a5; font-size: 10px; }.api-task-input-row { min-height: 36px; border: 1px solid #e7ebf2; border-radius: 7px; margin-top: 6px; padding: 0 9px; color: #3f4f66; font-size: 12px; }.api-task-reference { overflow: hidden; color: #607087; text-overflow: ellipsis; white-space: nowrap; }.api-task-output-head, .api-task-output-row { display: grid; grid-template-columns: 1fr 1.1fr 1.1fr; align-items: center; gap: 8px; }.api-task-output-row { min-height: 35px; border: 1px solid #e7ebf2; border-radius: 7px; margin-top: 6px; padding: 0 9px; color: #3f4f66; font-size: 11px; }.api-task-card-empty { padding: 9px; color: #9aa4b2; font-size: 11px; text-align: center; }.api-task-response { display: flex; align-items: center; gap: 8px; padding: 4px 18px 15px; color: #627188; font-size: 11px; }.api-task-response code { border: 1px solid #e2e7ef; border-radius: 5px; background: #f7f8fb; padding: 3px 7px; color: #6e58bd; font-family: var(--font-mono); font-size: 10px; }.api-task-response button { margin-left: auto; border: 0; background: transparent; color: #5474e9; font-size: 10px; cursor: pointer; }.api-card-editor { display: grid; gap: 12px; }.api-editor-section { display: grid; gap: 8px; border-bottom: 1px solid #edf0f5; padding-bottom: 10px; }.api-editor-section > label { display: grid; grid-template-columns: 58px minmax(0, 1fr); align-items: center; gap: 8px; }.api-editor-section > label > span { color: #778397; font-size: 10px; }.api-editor-title { display: flex; align-items: center; gap: 7px; color: #344054; font-size: 11px; font-weight: 650; }.api-editor-input-row { display: grid; grid-template-columns: .8fr .8fr 1.2fr .75fr 21px; align-items: center; gap: 5px; }.api-editor-output-row { display: grid; grid-template-columns: .8fr 1fr 1fr 21px; align-items: center; gap: 5px; }.api-editor-input-row :deep(.el-input__wrapper), .api-editor-input-row :deep(.el-select__wrapper), .api-editor-output-row :deep(.el-input__wrapper) { min-height: 29px; padding: 0 7px; font-size: 10px; }
.api-task-card.collapsed .api-task-card-header { padding-bottom: 17px; }.api-task-card-body { display: grid; gap: 0; }.api-task-card-title > div { min-width: 0; }.api-card-operation-select { display: block; width: min(390px, 100%); margin-top: 7px; }.api-card-operation-select :deep(.el-select__wrapper) { min-height: 29px; border-color: #dbe2f0; background: rgba(255, 255, 255, .78); font-size: 11px; }.api-task-card-section-title { flex-wrap: wrap; }.api-card-add-button { display: inline-flex; align-items: center; gap: 3px; margin-left: auto; border: 0; background: transparent; color: #5474e9; font-size: 10px; cursor: pointer; }.api-card-add-button:hover { color: #3457db; }.api-card-input-head, .api-card-input-edit-row { display: grid; grid-template-columns: .76fr .88fr 1.18fr .68fr 30px 22px; align-items: center; gap: 6px; }.api-card-output-head, .api-card-output-edit-row { display: grid; grid-template-columns: .78fr 1fr 1fr 30px 22px; align-items: center; gap: 6px; }.api-card-input-head, .api-card-output-head { padding: 0 7px 5px; color: #8b95a5; font-size: 9px; }.api-card-input-head > span, .api-card-output-head > span { white-space: nowrap; }.api-card-input-edit-row, .api-card-output-edit-row { margin-top: 6px; }.api-card-input-edit-row :deep(.el-input__wrapper), .api-card-input-edit-row :deep(.el-select__wrapper), .api-card-output-edit-row :deep(.el-input__wrapper) { min-height: 30px; padding: 0 7px; font-size: 10px; }.api-card-remove-button { display: grid; width: 22px; height: 28px; place-items: center; border: 0; border-radius: 5px; background: transparent; color: #9aa4b2; cursor: pointer; }.api-card-remove-button:hover { background: #fff0f0; color: #ce5d66; }.api-task-response-hint { margin-left: auto; color: #98a2b3; font-size: 10px; }.api-task-card .el-select, .api-task-card .el-input { min-width: 0; }
.api-task-card-shell { position: relative; overflow: visible; }.sequence-step.is-api-request { position: relative; overflow: visible; }.api-task-floating-actions { position: absolute; top: 12px; right: -116px; z-index: 6; display: grid; width: 96px; gap: 7px; }.api-task-floating-actions button { display: flex; min-height: 32px; align-items: center; gap: 7px; border: 1px solid #dfe4ed; border-radius: 8px; background: #fff; padding: 7px 10px; color: #596579; box-shadow: 0 2px 6px rgba(25, 36, 58, .08); font-size: 11px; cursor: pointer; }.api-task-floating-actions button:hover { border-color: #b8aaf3; background: #f8f6ff; color: #6549c7; box-shadow: 0 4px 12px rgba(70, 53, 145, .14); }.api-task-floating-actions button:last-child:hover { border-color: #f0c8cd; background: #fff5f5; color: #c4545e; }.api-task-floating-actions svg.rotated { transform: rotate(-90deg); }.api-task-card-title { cursor: pointer; }.api-card-operation-summary { display: flex; width: min(390px, 100%); align-items: center; gap: 9px; margin-top: 7px; border: 1px solid #dbe2f0; border-radius: 6px; background: rgba(255, 255, 255, .8); padding: 6px 9px; color: #3f4f66; font-family: var(--font-mono); font-size: 11px; text-align: left; cursor: pointer; }.api-card-operation-summary:hover { border-color: #9e8bea; background: #fff; }.api-card-operation-summary small { margin-left: auto; overflow: hidden; color: #8b95a5; font-family: inherit; font-size: 9px; text-overflow: ellipsis; white-space: nowrap; }.sequence-step + .sequence-breakpoint { z-index: 4; margin-top: -15px; }.sequence-step + .sequence-breakpoint .sequence-insert-button { box-shadow: 0 3px 10px rgba(89, 66, 193, .2); }
.rail-memory-card { display: flex; min-height: 190px; flex-direction: column; }.workspace-variable-list { min-height: 0; overflow: auto; margin-top: 8px; padding-right: 3px; }.workspace-variable-item { border: 1px solid #e7ebf2; border-radius: 7px; background: #fbfcfe; margin-bottom: 7px; padding: 8px 9px; }.workspace-variable-item:last-child { margin-bottom: 0; }.workspace-variable-name { display: flex; align-items: center; justify-content: space-between; gap: 8px; }.workspace-variable-name code { overflow: hidden; color: #5f4bb0; font-family: var(--font-mono); font-size: 10px; text-overflow: ellipsis; white-space: nowrap; }.workspace-variable-name span { flex: 0 0 auto; border-radius: 4px; background: #eef2ff; padding: 2px 5px; color: #6073ac; font-size: 9px; }.workspace-variable-item pre { max-height: 84px; overflow: auto; margin: 6px 0 0; color: #526175; font-family: var(--font-mono); font-size: 10px; line-height: 1.45; white-space: pre-wrap; overflow-wrap: anywhere; }.workspace-variable-empty { min-height: 120px; }
.api-card-unlink-button { display: grid; width: 22px; height: 28px; place-items: center; border: 0; border-radius: 5px; background: transparent; color: #8b95a5; font-size: 16px; line-height: 1; cursor: pointer; }.api-card-unlink-button:hover { background: #fff7e8; color: #c58a2c; }.sequence-link-actions { position: relative; z-index: 5; display: flex; align-items: center; gap: 5px; }.sequence-link-actions .sequence-unlink-button { display: grid; width: 22px; height: 22px; place-items: center; border: 1px solid #f0d9dc; border-radius: 50%; background: #fff; color: #c4545e; box-shadow: 0 2px 6px rgba(25, 36, 58, .1); font-size: 15px; line-height: 1; cursor: pointer; opacity: 0; }.sequence-breakpoint:hover .sequence-unlink-button, .sequence-unlink-button:focus-visible { opacity: 1; }.sequence-unlink-button:hover { border-color: #df9da4; background: #fff5f5; }
.flow-graph-canvas { position: relative; min-width: 0; min-height: 0; height: 100%; flex: 1 1 0; overflow: hidden; container-type: inline-size; }.flow-graph-canvas :deep(.vue-flow) { min-height: 0; height: 100%; }.flow-node-card.api-flow-node { display: block; width: 666px; max-width: calc(100vw - 420px); min-height: 0; border: 0; border-left: 0; border-radius: 0; background: transparent; padding: 0; box-shadow: none; overflow: visible; cursor: grab; }.flow-node-card.api-flow-node:active { cursor: grabbing; }.flow-node-card.api-flow-node:hover { border: 0; box-shadow: none; transform: none; }.api-flow-node.selected .api-task-card { border-color: #9e8bea; box-shadow: 0 0 0 3px #e7e1ff, 0 8px 22px rgba(70, 53, 145, .12); }.api-flow-handle { z-index: 8; width: 14px; height: 14px; border: 3px solid #fff; border-radius: 50%; background: #5678f5; box-shadow: 0 0 0 2px #b8c7ff, 0 2px 7px rgba(69, 52, 142, .2); }.graph-source-add-handle { z-index: 10; border-radius: 50%; background: #fff; cursor: crosshair; }.graph-add-root { position: absolute; top: 50%; left: 50%; z-index: 12; display: inline-flex; align-items: center; gap: 6px; border: 1px solid #cfc6ff; border-radius: 8px; background: #fff; padding: 10px 14px; color: #6549c7; box-shadow: 0 5px 16px rgba(70, 53, 145, .12); cursor: pointer; transform: translate(-50%, -50%); }.graph-add-root:hover { border-color: #9e8bea; background: #f8f6ff; }
.api-task-card-header { padding: 12px 14px 9px; }
.api-task-card-section { margin: 0 10px 8px; padding: 9px; }
.api-task-card-section-title { margin-bottom: 7px; font-size: 12px; }
.api-task-response { padding: 3px 14px 11px; }
.api-card-input-head, .api-card-input-edit-row { grid-template-columns: minmax(0, .76fr) minmax(0, .88fr) minmax(0, 1.18fr) minmax(0, .68fr) 30px 20px; gap: 4px; }
.api-card-output-head, .api-card-output-edit-row { grid-template-columns: minmax(0, .78fr) minmax(0, 1fr) minmax(0, 1fr) 30px 20px; gap: 4px; }
.api-card-input-edit-row :deep(.el-input__wrapper), .api-card-input-edit-row :deep(.el-select__wrapper), .api-card-output-edit-row :deep(.el-input__wrapper) { min-height: 27px; padding: 0 5px; font-size: 9px; }
.api-card-remove-button, .api-card-unlink-button { width: 20px; height: 26px; }
.graph-source-add-handle { width: 24px; height: 24px; border: 3px solid #94b5ff; box-shadow: 0 2px 7px rgba(72, 127, 255, .2); transition: width .15s ease, height .15s ease, transform .15s ease, border-color .15s ease, background-color .15s ease; } .api-flow-node:hover .graph-source-add-handle, .api-flow-node.selected .graph-source-add-handle, .api-flow-node:focus-within .graph-source-add-handle { width: 32px; height: 32px; border-width: 4px; }

.graph-source-add-handle::after { position: absolute; top: 50%; left: 50%; color: #487fff; content: "+"; font-size: 17px; font-weight: 500; line-height: 1; transform: translate(-50%, -53%); pointer-events: none; }


.graph-source-add-handle:hover, .graph-source-add-handle:active { border-color: #487fff; background: #fff; }
@container (max-width: 620px) {
  .flow-node-card.api-flow-node { width: min(666px, calc(100cqw - 48px)); max-width: none; }
  .api-task-card-header { padding: 10px 11px 8px; }
  .api-task-card-section { margin: 0 8px 7px; padding: 8px; }
  .api-task-card-section-title { font-size: 11px; }
  .api-card-input-head, .api-card-input-edit-row { grid-template-columns: minmax(0, .72fr) minmax(0, .82fr) minmax(0, 1fr) minmax(0, .62fr) 30px 18px; gap: 3px; }
  .api-card-output-head, .api-card-output-edit-row { grid-template-columns: minmax(0, .72fr) minmax(0, 1fr) minmax(0, 1fr) 30px 18px; gap: 3px; }
  .api-card-remove-button, .api-card-unlink-button { width: 18px; }
}

/* Keep destructive actions in a dedicated tail column.  The relation column
   stays reserved even for fixed-value inputs (which have no unlink action),
   so switching modes never shifts the delete button into the value columns. */
.api-card-input-head,
.api-card-input-edit-row {
  grid-template-columns: minmax(0, .76fr) minmax(0, .88fr) minmax(0, 1.18fr) minmax(0, .68fr) 34px 42px;
  column-gap: 0;
}
.api-card-output-head,
.api-card-output-edit-row {
  grid-template-columns: minmax(0, .78fr) minmax(0, 1fr) minmax(0, 1fr) 34px 42px;
  column-gap: 0;
}
.api-card-input-head > span:last-child,
.api-card-output-head > span:last-child {
  padding-left: 10px;
  border-left: 1px solid #e8ecf3;
  text-align: center;
}
.api-card-input-edit-row .api-card-unlink-button,
.api-card-input-edit-row .api-card-unlink-placeholder,
.api-card-output-edit-row .api-card-unlink-button {
  width: 34px;
  min-width: 34px;
  justify-self: stretch;
}
.api-card-input-edit-row .api-card-remove-button,
.api-card-output-edit-row .api-card-remove-button {
  width: 42px;
  min-width: 42px;
  justify-self: stretch;
  border-left: 1px solid #e8ecf3;
  border-radius: 0 7px 7px 0;
  padding: 0 8px;
}
.api-card-unlink-placeholder { display: block; height: 100%; min-height: 34px; }

/* The legacy Code Run editor uses the same fixed tail-column rule.  Keep its
   three value columns stable while reserving a wider, visually separated
   delete column at the far right. */
.code-input-head,
.code-input-row {
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr) minmax(0, .82fr) 42px;
  column-gap: 0;
}
.code-output-head,
.code-output-row {
  grid-template-columns: minmax(0, 1fr) minmax(0, .82fr) 42px;
  column-gap: 0;
}
.code-input-head > span:last-child,
.code-output-head > span:last-child {
  padding-left: 10px;
  border-left: 1px solid #e8ecf3;
  text-align: center;
}
.code-input-row .code-remove-button,
.code-output-row .code-remove-button {
  width: 42px;
  min-width: 42px;
  height: 100%;
  min-height: 34px;
  justify-self: stretch;
  border-left: 1px solid #e8ecf3;
  border-radius: 0 7px 7px 0;
  padding: 0 10px;
}
.api-task-floating-actions { opacity: 0; visibility: hidden; pointer-events: none; transform: none; transition: opacity .15s ease, visibility .15s ease; }
.api-flow-node:focus { outline: none; }
.api-flow-node.selected .api-task-floating-actions, .api-flow-node:focus-within .api-task-floating-actions { opacity: 1; visibility: visible; pointer-events: auto; transform: none; }
.api-schema-button { display: inline-grid; width: 22px; height: 22px; place-items: center; margin-left: 4px; border: 0; border-radius: 6px; background: #f0efff; color: #7357d4; cursor: pointer; vertical-align: middle; }.api-schema-button:hover { background: #e4dfff; color: #5c42c1; }
.api-schema-dialog { display: grid; gap: 14px; }.api-schema-dialog-source { display: flex; align-items: center; gap: 8px; border: 1px solid #e1e5f2; border-radius: 8px; background: #f8f9ff; padding: 10px 12px; color: #4b6092; }.api-schema-dialog-source strong { color: #2e446f; font-family: var(--font-mono); font-size: 13px; }.api-schema-dialog-source span { overflow: hidden; color: #8893a8; font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }.api-schema-dialog-toolbar { display: flex; align-items: center; justify-content: space-between; gap: 12px; color: #8792a6; font-size: 11px; }.api-schema-dialog-toolbar > div { display: flex; flex: 0 0 auto; gap: 6px; }.api-schema-dialog-toolbar button { border: 0; background: transparent; color: #5474e9; font-size: 11px; cursor: pointer; }.api-schema-dialog-toolbar button:hover { color: #3457db; }.api-schema-dialog-grid { display: grid; min-height: 260px; grid-template-columns: 1fr 1fr; gap: 12px; }.api-schema-dialog-section { min-width: 0; overflow: hidden; border: 1px solid #e3e7ef; border-radius: 8px; }.api-schema-dialog-section-head { display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid #edf0f5; padding: 10px 12px; color: #344054; }.api-schema-dialog-section-head strong { font-size: 12px; }.api-schema-dialog-section-head span { border-radius: 10px; background: #f0efff; padding: 2px 7px; color: #7357d4; font-size: 10px; }.api-schema-candidate-list { max-height: 330px; overflow: auto; padding: 6px; }.api-schema-candidate { display: flex; min-width: 0; align-items: flex-start; gap: 8px; border-radius: 6px; padding: 8px 7px; cursor: pointer; }.api-schema-candidate:hover { background: #f7f8fc; }.api-schema-candidate > input { width: 15px; height: 15px; flex: 0 0 auto; margin-top: 2px; accent-color: #6549c7; }.api-schema-candidate-main { display: grid; min-width: 0; flex: 1; gap: 3px; }.api-schema-candidate-main strong { overflow: hidden; color: #344054; font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }.api-schema-candidate-main small { color: #8290a6; font-size: 10px; }.api-schema-candidate-main em { overflow: hidden; color: #9aa4b2; font-size: 10px; font-style: normal; text-overflow: ellipsis; white-space: nowrap; }.api-schema-candidate code { max-width: 120px; overflow: hidden; border-radius: 4px; background: #f4f5fb; padding: 3px 5px; color: #6e58bd; font-family: var(--font-mono); font-size: 9px; text-overflow: ellipsis; white-space: nowrap; }.api-schema-dialog-empty { display: grid; min-height: 180px; place-items: center; padding: 16px; color: #a0a9b7; font-size: 11px; text-align: center; }
.api-hook-editor { margin: 0 14px 10px; border: 1px solid #edf0f5; border-radius: 8px; background: #fbfcff; padding: 9px 11px 11px; }.api-hook-editor summary { display: flex; align-items: center; gap: 7px; color: #344054; font-size: 11px; font-weight: 650; cursor: pointer; list-style: none; }.api-hook-editor summary::-webkit-details-marker { display: none; }.api-hook-editor summary code { margin-left: auto; border-radius: 4px; background: #f0efff; padding: 3px 5px; color: #6e58bd; font-family: var(--font-mono); font-size: 9px; font-weight: 500; }.api-hook-textarea { display: block; margin-top: 8px; }.api-hook-textarea :deep(.el-textarea__inner) { min-height: 74px !important; padding: 8px 9px; background: #fff; color: #344054; font-family: var(--font-mono); font-size: 10px; line-height: 1.45; resize: vertical; }.api-response-picker-button { margin-left: auto; }.api-response-picker-button + .api-card-add-button { margin-left: 0; }.response-json-picker { display: grid; min-height: 360px; grid-template-columns: minmax(0, 1.05fr) minmax(0, .95fr); gap: 12px; }.response-json-preview, .response-json-paths { min-width: 0; overflow: hidden; border: 1px solid #e3e7ef; border-radius: 8px; background: #fbfcff; }.response-json-picker-title { display: grid; gap: 3px; border-bottom: 1px solid #edf0f5; padding: 10px 12px; }.response-json-picker-title strong { color: #344054; font-size: 12px; }.response-json-picker-title span { color: #8a94a6; font-size: 10px; }.response-json-preview pre { max-height: 410px; margin: 0; overflow: auto; padding: 12px; color: #4c5b71; font-family: var(--font-mono); font-size: 10px; line-height: 1.5; white-space: pre-wrap; word-break: break-word; }.response-json-paths { display: flex; flex-direction: column; }.response-json-paths > .response-json-path { display: flex; min-width: 0; align-items: center; gap: 7px; border: 0; border-bottom: 1px solid #f0f2f6; background: transparent; padding: 8px 10px; color: #344054; text-align: left; cursor: pointer; }.response-json-paths > .response-json-path:hover { background: #f3f1ff; }.response-json-path span { display: flex; min-width: 0; align-items: center; gap: 6px; }.response-json-path code { max-width: 160px; overflow: hidden; color: #6e58bd; font-family: var(--font-mono); font-size: 9px; text-overflow: ellipsis; white-space: nowrap; }.response-json-path strong { overflow: hidden; font-size: 10px; text-overflow: ellipsis; white-space: nowrap; }.response-json-path small { color: #8a94a6; font-size: 9px; }.response-json-path em { min-width: 0; flex: 1; overflow: hidden; color: #99a3b2; font-family: var(--font-mono); font-size: 9px; font-style: normal; text-overflow: ellipsis; white-space: nowrap; }.response-json-path > svg { flex: 0 0 auto; color: #6549c7; }
@media (max-width: 780px) { .api-schema-dialog-grid { grid-template-columns: 1fr; } .api-schema-dialog-toolbar { align-items: flex-start; flex-direction: column; } }
.api-card-title-row { display: flex; min-width: 0; align-items: center; gap: 5px; }
.api-card-title-row strong { display: inline-flex; min-width: 0; align-items: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.api-card-title-row .api-card-help, .api-card-title-row .api-schema-button { flex: 0 0 auto; }
.flow-confirm-backdrop { position: fixed; inset: 0; z-index: 4000; display: grid; place-items: center; overflow: auto; padding: 20px; background: rgba(15, 23, 42, .48); }
.flow-confirm-dialog { width: min(420px, calc(100vw - 32px)); border: 1px solid #e3e7ef; border-radius: 12px; background: #fff; padding: 20px; box-shadow: 0 20px 60px rgba(25, 36, 58, .24); color: #344054; outline: none; }
.flow-confirm-header { display: flex; align-items: flex-start; gap: 12px; }
.flow-confirm-icon { display: grid; width: 34px; height: 34px; flex: 0 0 auto; place-items: center; border-radius: 9px; background: #fff1f1; color: #c4545e; }
.flow-confirm-copy { min-width: 0; }
.flow-confirm-copy h3 { margin: 1px 0 7px; color: #273247; font-size: 15px; font-weight: 700; }
.flow-confirm-copy p { margin: 0; color: #667085; font-size: 12px; line-height: 1.55; overflow-wrap: anywhere; }
.flow-confirm-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 22px; }
.flow-confirm-button { min-width: 72px; min-height: 32px; border: 1px solid #d8dee9; border-radius: 7px; background: #fff; padding: 6px 12px; color: #596579; font-size: 12px; cursor: pointer; }
.flow-confirm-button:hover:not(:disabled) { border-color: #aeb9cb; background: #f8f9fb; }
.flow-confirm-button.is-danger { border-color: #c4545e; background: #c4545e; color: #fff; }
.flow-confirm-button.is-danger:hover:not(:disabled) { border-color: #b3444f; background: #b3444f; }
.flow-confirm-button:disabled { opacity: .55; cursor: not-allowed; }
.api-card-operation-select :deep(.el-select__wrapper) { overflow: hidden; }
:global(.api-operation-popper.el-popper) { max-width: calc(100vw - 24px); overflow: hidden; padding: 4px 0; }
/* fit-input-width writes the measured trigger width as an inline style on
   .el-select-dropdown.  Do not override that value with a fixed width here;
   the card can be narrower on small canvases. */
:global(.api-operation-popper.el-select-dropdown) { box-sizing: border-box; max-width: calc(100vw - 24px); overflow: hidden; }
:global(.api-operation-popper .el-select-dropdown__wrap) { max-height: min(320px, calc(100vh - 120px)); overflow-y: auto; }
:global(.api-operation-popper .el-select-dropdown__list) { padding: 4px 0; }
:global(.api-operation-popper .el-select-dropdown__item) { min-height: 32px; height: auto; padding: 7px 12px; overflow: hidden; line-height: 1.35; text-overflow: ellipsis; white-space: nowrap; }

/* The operation picker is part of the card header, so its trigger and menu use
   the same width as the card instead of leaving a narrow, detached control. */
.api-card-operation-select { width: 100%; max-width: 100%; margin-top: 6px; }
.api-task-card-title > div { flex: 1 1 auto; min-width: 0; }
.api-card-operation-select :deep(.el-select__wrapper) { min-height: 34px; border-color: #d3dcf0; background: rgba(255, 255, 255, .92); padding: 0 10px; font-size: 12px; }
.api-card-operation-select :deep(.el-select__placeholder), .api-card-operation-select :deep(.el-select__selected-item) { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.api-card-operation-summary { width: 100%; max-width: 100%; box-sizing: border-box; min-height: 34px; margin-top: 6px; padding: 7px 10px; font-size: 12px; }

/* Keep the edit trigger full width while the header is a flex row.  Without
   an explicit flex basis the select is shrink-to-fit before Element Plus
   measures it for fit-input-width, which makes the menu jump to a narrow
   width on the first click. */
.api-task-card-header > .api-task-card-title { flex: 1 1 auto; min-width: 0; }
.api-task-card-title > div { width: 100%; min-width: 0; }
.api-card-operation-select { display: block; flex: 1 1 auto; width: 100% !important; min-width: 0; }
.api-card-operation-select :deep(.el-select__wrapper) { width: 100%; box-sizing: border-box; }

/* Compact the card vertically while keeping the primary labels readable. */
.api-task-card-header { padding: 14px 16px 10px; }
.api-task-card-section { margin: 0 12px 7px; padding: 10px 11px 8px; }
.api-task-card-section-title { margin-bottom: 8px; font-size: 13px; }
.api-card-add-button { font-size: 11px; }
.api-card-input-head, .api-card-output-head { padding: 0 7px 4px; font-size: 10px; }
.api-card-input-edit-row, .api-card-output-edit-row { margin-top: 5px; }
.api-card-input-edit-row :deep(.el-input__wrapper), .api-card-input-edit-row :deep(.el-select__wrapper), .api-card-output-edit-row :deep(.el-input__wrapper) { min-height: 30px; padding: 0 7px; font-size: 11px; }
.api-task-response { padding: 3px 16px 10px; font-size: 12px; }

/* Keep the FastGPT density: the card remains readable at 100% while the
   repeated section chrome does not add a large blank band between rows. */
.api-task-card-header { padding: 12px 14px 8px; }
.api-task-card-section { margin: 0 10px 6px; padding: 8px 9px 7px; }
.api-task-card-section-title { margin-bottom: 6px; }
.api-task-response { padding: 2px 14px 8px; }

/* FastGPT-style parameter tables: cells touch each other and rows do not
   carry an extra vertical gutter.  The section itself remains inset from the
   card, but the table grid uses the full available width. */
.api-card-input-head, .api-card-input-edit-row,
.api-card-output-head, .api-card-output-edit-row {
  column-gap: 0;
  row-gap: 0;
}
.api-card-input-head, .api-card-output-head { padding-right: 0; padding-left: 0; }
.api-card-input-edit-row, .api-card-output-edit-row { margin-top: 0; }
.api-card-input-edit-row :deep(.el-input__wrapper),
.api-card-input-edit-row :deep(.el-select__wrapper),
.api-card-output-edit-row :deep(.el-input__wrapper) {
  border-radius: 0;
}

/* Vue Flow chooses the edge geometry from the selected handle's position. Four
   anchors let a card connect from whichever side is closest to its neighbour. */
.api-connection-target, .api-connection-source { z-index: 9; width: 12px; height: 12px; border: 3px solid #fff; border-radius: 50%; box-shadow: 0 0 0 2px #b8c7ff, 0 2px 7px rgba(69, 52, 142, .16); opacity: .45; transition: opacity .15s ease, transform .15s ease, background-color .15s ease; }
.api-connection-target { background: #5678f5; }
.api-connection-source { background: #fff; border-color: #94b5ff; cursor: crosshair; opacity: 0; pointer-events: none; }
.api-flow-node:hover .api-connection-target, .api-flow-node.selected .api-connection-target, .api-flow-node:focus-within .api-connection-target { opacity: .78; }
.api-flow-node:hover .api-connection-source, .api-flow-node.selected .api-connection-source, .api-flow-node:focus-within .api-connection-source { opacity: 1; pointer-events: auto; }
.api-connection-source:hover { background: #edf2ff; border-color: #487fff; transform: scale(1.14); }
.api-connection-target-bottom { opacity: 0; }
.api-flow-node:hover .api-connection-target-bottom, .api-flow-node.selected .api-connection-target-bottom, .api-flow-node:focus-within .api-connection-target-bottom { opacity: .2; }
.graph-source-add-handle.api-connection-source-bottom { opacity: 1; }
.flow-node-card.api-flow-node { width: min(666px, calc(100cqw - 48px)); max-width: 100%; }
.api-hook-textarea.hook-code-editor {
  display: block;
  min-height: 132px;
  margin-top: 8px;
  overflow: hidden;
  border: 1px solid #dfe4ee;
  border-radius: 7px;
  background: #fff;
  transition: border-color .15s ease, box-shadow .15s ease;
}
.api-hook-textarea.hook-code-editor:focus-within {
  border-color: #8ea8ff;
  box-shadow: 0 0 0 2px rgba(86, 120, 245, .12);
}
.api-hook-textarea :deep(.cm-editor) {
  min-height: 132px;
  max-height: 340px;
  color: #26354d;
  background: #fff;
  font-family: var(--font-mono);
  font-size: 11px;
  line-height: 1.55;
}
.api-hook-textarea :deep(.cm-scroller) { min-height: 132px; overflow: auto; }
.api-hook-textarea :deep(.cm-content) { min-height: 132px; padding: 8px 0; }
.api-hook-textarea :deep(.cm-line) { padding: 0 10px; }
.api-hook-textarea :deep(.cm-gutters) { border-right: 1px solid #eef1f6; background: #fbfcfe; color: #9aa4b2; }
.api-hook-textarea :deep(.cm-activeLine) { background: #f7f8ff; }
.api-hook-textarea :deep(.cm-activeLineGutter) { background: #f0f2ff; color: #647cf0; }
.api-hook-textarea :deep(.cm-tooltip) { z-index: 20; border: 1px solid #dfe4ef; border-radius: 7px; box-shadow: 0 8px 24px rgba(25, 36, 58, .14); }
.api-hook-textarea :deep(.cm-tooltip-autocomplete ul) { max-height: 220px; font-family: var(--font-sans, system-ui); font-size: 11px; }
.api-hook-textarea :deep(.cm-completionLabel) { color: #344054; }
.api-hook-textarea :deep(.cm-completionDetail) { color: #7b8799; }

/* FastGPT-style parameter tables.  Each editable row is one compact table
   surface: the cells share a border, controls touch at the separators, and
   the action cells stay part of the same row instead of floating beside it. */
.api-card-input-head,
.api-card-input-edit-row,
.api-card-output-head,
.api-card-output-edit-row {
  align-items: stretch;
  min-width: 0;
}

.api-card-input-head,
.api-card-output-head {
  min-height: 22px;
  align-items: center;
  color: #7b8799;
  font-size: 10px;
  font-weight: 500;
  line-height: 1.25;
  letter-spacing: .01em;
}

.api-card-input-head > span,
.api-card-output-head > span {
  min-width: 0;
  overflow: hidden;
  padding: 0 9px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.api-card-input-edit-row,
.api-card-output-edit-row {
  min-height: 36px;
  margin-top: 6px;
  overflow: hidden;
  border: 1px solid #dfe5ef;
  border-radius: 8px;
  background: #fff;
  box-shadow: 0 1px 2px rgba(31, 41, 55, .025);
  transition: border-color .15s ease, box-shadow .15s ease;
}

.api-card-input-edit-row:focus-within,
.api-card-output-edit-row:focus-within {
  border-color: #9db5ff;
  box-shadow: 0 0 0 2px rgba(86, 120, 245, .1);
}

/* Element Plus renders each editor as a wrapper.  Remove its independent
   chrome so the row's outer border and the one-pixel cell dividers form a
   single table row, matching FastGPT's fused input cells. */
.api-card-input-edit-row > .el-input,
.api-card-input-edit-row > .el-select,
.api-card-output-edit-row > .el-input {
  display: block;
  min-width: 0;
  height: 100%;
  border-right: 1px solid #e8ecf3;
}

.api-card-input-edit-row > .el-input:last-of-type,
.api-card-input-edit-row > .el-select:last-of-type,
.api-card-output-edit-row > .el-input:last-of-type {
  border-right: 0;
}

.api-card-input-edit-row :deep(.el-input__wrapper),
.api-card-input-edit-row :deep(.el-select__wrapper),
.api-card-output-edit-row :deep(.el-input__wrapper) {
  width: 100%;
  min-height: 34px;
  height: 100%;
  box-sizing: border-box;
  border: 0;
  border-radius: 0;
  background: transparent;
  padding: 0 9px;
  box-shadow: none;
  font-size: 11px;
}

.api-card-input-edit-row :deep(.el-input__wrapper:hover),
.api-card-input-edit-row :deep(.el-select__wrapper:hover),
.api-card-output-edit-row :deep(.el-input__wrapper:hover),
.api-card-input-edit-row :deep(.el-input__wrapper.is-focus),
.api-card-input-edit-row :deep(.el-select__wrapper.is-focused),
.api-card-output-edit-row :deep(.el-input__wrapper.is-focus) {
  background: #fbfcff;
  box-shadow: none;
}

.api-card-input-edit-row :deep(.el-input__inner),
.api-card-output-edit-row :deep(.el-input__inner) {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.api-card-input-edit-row .api-card-unlink-button,
.api-card-input-edit-row .api-card-remove-button,
.api-card-output-edit-row .api-card-unlink-button,
.api-card-output-edit-row .api-card-remove-button {
  width: auto;
  height: 100%;
  min-height: 34px;
  border-radius: 0;
  background: transparent;
}

.api-card-input-edit-row .api-card-unlink-button,
.api-card-output-edit-row .api-card-unlink-button {
  border-right: 1px solid #e8ecf3;
}

.api-card-input-edit-row .api-card-unlink-button:hover,
.api-card-input-edit-row .api-card-remove-button:hover,
.api-card-output-edit-row .api-card-unlink-button:hover,
.api-card-output-edit-row .api-card-remove-button:hover {
  background: #f7f8ff;
}

.api-card-input-edit-row .api-card-remove-button:hover,
.api-card-output-edit-row .api-card-remove-button:hover {
  background: #fff5f5;
}

.api-task-card-empty {
  min-height: 34px;
  display: grid;
  place-items: center;
  border: 1px dashed #e3e8f1;
  border-radius: 8px;
  color: #9aa4b2;
  font-size: 11px;
}

@container (max-width: 620px) {
  .api-card-input-head,
  .api-card-output-head {
    font-size: 9px;
  }

  .api-card-input-head > span,
  .api-card-output-head > span,
  .api-card-input-edit-row :deep(.el-input__wrapper),
  .api-card-input-edit-row :deep(.el-select__wrapper),
  .api-card-output-edit-row :deep(.el-input__wrapper) {
    padding-right: 6px;
    padding-left: 6px;
  }

  .api-card-input-edit-row,
  .api-card-output-edit-row {
    min-height: 32px;
  }

  .api-card-input-edit-row :deep(.el-input__wrapper),
  .api-card-input-edit-row :deep(.el-select__wrapper),
  .api-card-output-edit-row :deep(.el-input__wrapper),
  .api-card-input-edit-row .api-card-unlink-button,
  .api-card-input-edit-row .api-card-remove-button,
  .api-card-output-edit-row .api-card-unlink-button,
  .api-card-output-edit-row .api-card-remove-button {
    min-height: 30px;
  }
}

/* Keep destructive actions in their own tail column.  The data cells retain
   the FastGPT-style fused table surface, while the delete control gets a
   dedicated hit area and enough breathing room so it cannot squeeze or
   overlap the value columns. */
.api-card-input-head,
.api-card-input-edit-row {
  grid-template-columns: minmax(0, .74fr) minmax(0, .86fr) minmax(0, 1.16fr) minmax(0, .68fr) 34px 44px;
}
.api-card-output-head,
.api-card-output-edit-row {
  grid-template-columns: minmax(0, .78fr) minmax(0, 1fr) minmax(0, 1fr) 34px 44px;
}
.api-card-input-edit-row,
.api-card-output-edit-row {
  overflow: visible;
  padding-right: 7px;
}
.api-card-input-edit-row .api-card-remove-button,
.api-card-output-edit-row .api-card-remove-button {
  width: 36px;
  min-width: 36px;
  height: 30px;
  min-height: 30px;
  margin-left: 8px;
  border: 0;
  border-radius: 0;
  background: transparent;
  box-shadow: none;
}
.api-card-input-edit-row .api-card-remove-button:hover,
.api-card-output-edit-row .api-card-remove-button:hover {
  background: #fff5f5;
}
@container (max-width: 620px) {
  .api-card-input-head,
  .api-card-input-edit-row {
    grid-template-columns: minmax(0, .7fr) minmax(0, .82fr) minmax(0, 1fr) minmax(0, .62fr) 30px 40px;
  }
  .api-card-output-head,
  .api-card-output-edit-row {
    grid-template-columns: minmax(0, .72fr) minmax(0, .94fr) minmax(0, .94fr) 30px 40px;
  }
}

/* Code Run parameter rows use the same independent tail action column as
   API cards.  Keeping the delete target out of the data-cell grid prevents
   long references and types from pushing the action into a new implicit row. */
.code-run-input-head,
.code-run-input-row {
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.7fr) minmax(0, .72fr) 44px;
  column-gap: 0;
}
.code-run-output-head,
.code-run-output-row {
  grid-template-columns: minmax(0, 1fr) minmax(0, .72fr) 44px;
  column-gap: 0;
}
.code-run-input-head > span,
.code-run-output-head > span {
  min-width: 0;
  padding: 0 9px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.code-run-input-head > span:last-child,
.code-run-output-head > span:last-child {
  padding-right: 5px;
  padding-left: 5px;
  border-left: 1px solid #e8ecf3;
  text-align: center;
}
.code-run-input-row,
.code-run-output-row {
  min-width: 0;
  overflow: hidden;
  padding: 0;
}
.code-run-input-row > span,
.code-run-output-row > span {
  min-width: 0;
  overflow: hidden;
  padding: 0 9px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.code-run-input-row .code-remove-button,
.code-run-output-row .code-remove-button {
  width: 44px;
  min-width: 44px;
  height: 100%;
  min-height: 34px;
  justify-self: stretch;
  border-left: 1px solid #e8ecf3;
  border-radius: 0 7px 7px 0;
  padding: 0 11px;
}

@container (max-width: 620px) {
  .code-run-input-head,
  .code-run-input-row {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.55fr) minmax(0, .68fr) 40px;
  }
  .code-run-output-head,
  .code-run-output-row {
    grid-template-columns: minmax(0, 1fr) minmax(0, .68fr) 40px;
  }
  .code-run-input-row .code-remove-button,
  .code-run-output-row .code-remove-button {
    width: 40px;
    min-width: 40px;
  }
}
</style>
