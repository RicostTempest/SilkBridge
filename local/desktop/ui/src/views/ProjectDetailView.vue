<template>
  <div class="api-console" :class="{ 'is-detached-operation': isDetachedOperation }" :style="{ '--sidebar-width': `${sidebarWidth}px` }" @scroll.capture.passive="showScrollbarTemporarily">
    <aside v-if="!isDetachedOperation" class="api-tree-sidebar">
      <div class="sidebar-toolbar">
        <div class="sidebar-project-summary">
          <strong :title="project?.name || '项目'">{{ project?.name || '项目' }}</strong>
          <span>{{ filteredOperations.length }} 接口</span>
        </div>
        <div class="sidebar-toolbar-actions">
          <button class="workbench-icon-button" type="button" title="刷新接口列表" aria-label="刷新接口列表" @click="loadDocument(true)"><RefreshCw :size="15" /></button>
          <button
            class="workbench-icon-button"
            :class="{ 'is-active': allGroupsCollapsed }"
            type="button"
            :title="allGroupsCollapsed ? '展开全部分组' : '收起全部分组'"
            :aria-label="allGroupsCollapsed ? '展开全部分组' : '收起全部分组'"
            :aria-pressed="allGroupsCollapsed"
            :disabled="!operationGroups.length"
            @click="toggleAllGroups"
          >
            <component :is="allGroupsCollapsed ? ChevronsDownUp : ChevronsUpDown" :size="15" />
          </button>
        </div>
      </div>

      <div class="sidebar-search-row" :class="{ 'has-suggestions': showOperationSuggestions }">
        <el-input
          v-model="operationSearchKeyword"
          clearable
          placeholder="搜索接口、路径、说明"
          class="tree-search"
          @focus="searchSuggestionsOpen = true"
          @blur="searchSuggestionsOpen = false"
          @keydown.esc="searchSuggestionsOpen = false"
        >
          <template #prefix>
            <Search :size="14" />
          </template>
        </el-input>
        <button
          class="workbench-icon-button operation-locate-button"
          type="button"
          :disabled="!activeOperation"
          :title="activeOperation ? `定位当前接口：${operationTitle(activeOperation)}` : '右侧尚未打开接口'"
          aria-label="定位右侧当前接口"
          @mousedown.prevent
          @click="locateActiveOperation"
        >
          <LocateFixed :size="15" />
        </button>
        <div v-if="showOperationSuggestions" class="operation-search-suggestions" role="listbox" aria-label="匹配的 API">
          <div class="operation-search-suggestions-head">
            <span>匹配接口</span>
            <span>{{ filteredOperations.length }}</span>
          </div>
          <div v-if="filteredOperations.length" class="operation-search-suggestions-list">
            <button
              v-for="operation in operationSuggestionItems"
              :key="operation.key"
              type="button"
              class="operation-search-suggestion"
              role="option"
              :aria-selected="activeTab?.aggregateKey === operation.aggregateKey"
              :title="`${operationTitle(operation)} ${operation.path}`"
              @mousedown.prevent
              @click="selectOperationSuggestion(operation)"
            >
              <span class="method-badge compact" :class="`method-${operation.method.toLowerCase()}`">{{ operation.method }}</span>
              <span class="operation-search-suggestion-main">
                <strong>{{ operationTitle(operation) }}</strong>
                <span class="operation-search-suggestion-group">{{ operation.tags[0] || '未分组' }}</span>
                <code>{{ operation.path }}</code>
              </span>
            </button>
            <div v-if="filteredOperations.length > operationSuggestionLimit" class="operation-search-suggestions-more">
              还有 {{ filteredOperations.length - operationSuggestionLimit }} 个结果，请继续输入缩小范围
            </div>
          </div>
          <div v-else class="operation-search-suggestions-empty">没有匹配接口</div>
        </div>
      </div>

      <div ref="operationTreeRef" class="operation-tree">
        <section v-for="group in operationGroups" :key="group.name" class="tree-group">
          <button class="tree-group-head" :title="`${group.name}（${group.operations.length}）`" @click="toggleGroup(group.name)">
            <ChevronDown :size="14" :class="{ rotated: !collapsedGroups.has(group.name) }" />
            <span>{{ group.name }}</span>
            <em>{{ group.operations.length }}</em>
          </button>
          <div v-if="!collapsedGroups.has(group.name)" class="tree-group-body">
            <el-tooltip
              v-for="operation in group.operations"
              :key="operation.key"
              effect="light"
              placement="right"
              :show-after="260"
              :hide-after="0"
              :offset="8"
              popper-class="operation-tooltip"
            >
              <template #content>
                <span class="operation-tooltip-text">{{ operationTitle(operation) }} {{ operation.path }}</span>
              </template>
              <button
                class="tree-operation"
                :class="{ active: activeTab?.aggregateKey === operation.aggregateKey }"
                :data-operation-key="operation.key"
                :data-operation-aggregate-key="operation.aggregateKey"
                @click="openOperation(operation)"
              >
                <span class="method-badge compact" :class="`method-${operation.method.toLowerCase()}`">{{ operation.method }}</span>
                <span>
                  <strong>{{ operationTitle(operation) }}</strong>
                  <code>{{ operation.path }}</code>
                </span>
              </button>
            </el-tooltip>
          </div>
        </section>
        <el-empty v-if="!loadingDocument && !operationGroups.length" description="没有匹配接口" :image-size="54" />
      </div>
    </aside>
    <div v-if="!isDetachedOperation" class="sidebar-resizer" role="separator" aria-label="调整接口列表宽度" aria-orientation="vertical" @pointerdown="startSidebarResize"></div>

    <section class="api-doc-stage">
      <header v-if="!isDetachedOperation" class="api-topbar">
        <div class="open-tabs-shell">
          <div class="open-tabs-strip">
            <div
              v-if="hasOpenTabsOverflow"
              class="open-tabs-scrollbar"
              :class="{ 'is-scrolling': openTabsScrollbarVisible, 'is-dragging': openTabsScrollbarDragging }"
              aria-hidden="true"
              @pointerdown="startOpenTabsScrollbarDrag"
            >
              <div class="open-tabs-scrollbar-thumb" :style="openTabsScrollIndicatorStyle" />
            </div>
            <div ref="openTabsViewportRef" class="open-tabs" aria-label="已打开接口" @scroll="handleOpenTabsScroll" @wheel="handleOpenTabsWheel">
              <button
                v-if="settingsTabOpen"
                type="button"
                class="open-tab settings-tab"
                :class="{ active: settingsVisible }"
                aria-label="项目设置"
                @click="activateSettingsTab"
              >
                <Settings :size="13" />
                <span>项目设置</span>
                <X :size="13" class="open-tab-close" aria-label="关闭项目设置" @click.stop="closeSettingsTab" />
              </button>
              <button
                v-if="projectManagementTabOpen"
                type="button"
                class="open-tab settings-tab"
                :class="{ active: projectManagementVisible }"
                aria-label="项目管理"
                @click="activateProjectManagementTab"
              >
                <BriefcaseBusiness :size="13" />
                <span>项目管理</span>
                <X :size="13" class="open-tab-close" aria-label="关闭项目管理" @click.stop="closeProjectManagementTab" />
              </button>
              <button
                v-if="flowsTabOpen"
                type="button"
                class="open-tab settings-tab"
                :class="{ active: flowsVisible }"
                aria-label="业务编排"
                @click="activateFlowsTab"
              >
                <Workflow :size="13" />
                <span>业务编排</span>
                <X :size="13" class="open-tab-close" aria-label="关闭业务编排" @click.stop="closeFlowsTab" />
              </button>
              <el-tooltip
                v-for="(tab, tabIndex) in orderedOpenTabs"
                :key="tab.key"
                placement="bottom"
                :show-after="320"
                :hide-after="0"
                effect="light"
                :teleported="true"
                :disabled="tabContextMenu.visible"
                popper-class="open-tab-tooltip"
              >
                <template #content>
                  <div class="open-tab-tooltip-content">
                    <div v-for="row in tabTooltipRows(tab)" :key="row.label" class="open-tab-tooltip-row">
                      <span class="open-tab-tooltip-label">{{ row.label }}</span>
                      <span class="open-tab-tooltip-value">{{ row.value }}</span>
                    </div>
                  </div>
                </template>
                <button
                  class="open-tab"
                  :data-open-tab-key="tab.key"
                  :class="{ active: tab.key === activeOperationKey, 'is-pinned': tab.pinned }"
                  :aria-label="tabTooltipContent(tab)"
                  @click="activateOperationTab(tab.key)"
                  @contextmenu.prevent.stop="openTabContextMenu($event, tab, tabIndex)"
                >
                  <span class="method-badge compact" :class="`method-${tab.method.toLowerCase()}`">{{ tab.method }}</span>
                  <span>{{ tab.title }}</span>
                  <Pin v-if="tab.pinned" :size="11" class="open-tab-pin" />
                  <X :size="13" class="open-tab-close" @click.stop="closeTab(tab.key)" />
                </button>
              </el-tooltip>
              <span v-if="!openTabs.length && !settingsTabOpen && !projectManagementTabOpen && !flowsTabOpen" class="topbar-placeholder">选择左侧接口开始查看</span>
            </div>
          </div>
          <el-popover v-model:visible="openTabsDropdownVisible" placement="bottom-end" trigger="click" :width="360" :teleported="true" popper-class="open-tabs-popover">
            <template #reference>
              <button type="button" class="open-tabs-more" :aria-expanded="openTabsDropdownVisible" aria-label="查看全部已打开接口" title="查看全部已打开接口">
                <ChevronDown :size="16" />
              </button>
            </template>
            <div class="open-tabs-popover-content">
              <div class="open-tabs-popover-title">已打开接口 <span>{{ openTabs.length }}</span></div>
              <el-input v-model="openTabsSearchKeyword" class="open-tabs-popover-search" clearable placeholder="搜索接口" size="small">
                <template #prefix><Search :size="14" /></template>
              </el-input>
              <div v-if="filteredOpenTabs.length" class="open-tabs-popover-list">
                <div v-for="tab in filteredOpenTabs" :key="tab.key" class="open-tabs-popover-item" :class="{ active: tab.key === activeOperationKey }">
                  <button type="button" class="open-tabs-popover-select" :title="tab.title" @click="activateOpenTabFromList(tab.key)">
                    <span class="method-badge compact" :class="`method-${tab.method.toLowerCase()}`">{{ tab.method }}</span>
                    <span>{{ tab.title }}</span>
                  </button>
                  <button type="button" class="open-tabs-popover-close" :aria-label="`关闭 ${tab.title}`" title="关闭接口" @click="closeTab(tab.key)"><X :size="14" /></button>
                </div>
              </div>
              <div v-else class="open-tabs-popover-empty">{{ openTabs.length ? '没有匹配接口' : '暂无打开的接口' }}</div>
            </div>
          </el-popover>
        </div>

        <Teleport to="body">
          <div
            v-if="tabContextMenu.visible && tabContextMenuTab"
            ref="tabContextMenuRef"
            class="tab-context-menu-popover"
            data-tab-context-menu
            :style="{ left: `${tabContextMenu.x}px`, top: `${tabContextMenu.y}px` }"
            role="menu"
          >
            <div class="tab-context-menu-title" :title="tabContextMenuTab.title">
              <span class="method-badge compact" :class="`method-${tabContextMenuTab.method.toLowerCase()}`">{{ tabContextMenuTab.method }}</span>
              <span>{{ tabContextMenuTab.title }}</span>
            </div>
            <div class="tab-context-menu-divider" />
            <button type="button" class="tab-context-menu-item" role="menuitem" @click="runTabContextCommand('window')"><ExternalLink :size="13" />在新窗口打开</button>
            <button type="button" class="tab-context-menu-item" role="menuitem" @click="runTabContextCommand('locate')"><LocateFixed :size="13" />在侧边栏中定位</button>
            <div class="tab-context-menu-divider" />
            <button type="button" class="tab-context-menu-item" role="menuitem" @click="runTabContextCommand('pin')"><Pin :size="13" />{{ tabContextMenuTab.pinned ? '取消固定标签页' : '固定标签页' }}</button>
            <button type="button" class="tab-context-menu-item" role="menuitem" @click="runTabContextCommand('right')"><PanelRight :size="13" />拆分并右移</button>
            <button type="button" class="tab-context-menu-item" role="menuitem" @click="runTabContextCommand('bottom')"><PanelBottom :size="13" />拆分并下移</button>
            <div class="tab-context-menu-divider" />
            <button type="button" class="tab-context-menu-item" role="menuitem" @click="runTabContextCommand('close-others')"><X :size="13" />关闭其他标签页</button>
            <button type="button" class="tab-context-menu-item" role="menuitem" :disabled="tabContextMenu.tabIndex === 0" @click="runTabContextCommand('close-left')"><X :size="13" />关闭左侧标签页</button>
            <button type="button" class="tab-context-menu-item" role="menuitem" :disabled="tabContextMenu.tabIndex >= orderedOpenTabs.length - 1" @click="runTabContextCommand('close-right')"><X :size="13" />关闭右侧标签页</button>
            <button type="button" class="tab-context-menu-item" role="menuitem" @click="runTabContextCommand('close-all')"><X :size="13" />关闭全部标签页</button>
            <div class="tab-context-menu-divider" />
            <button type="button" class="tab-context-menu-item is-danger" role="menuitem" @click="runTabContextCommand('close')"><X :size="13" />关闭标签页</button>
          </div>
        </Teleport>
      </header>

      <SettingsWorkspace v-if="settingsVisible" v-model="settingsVisible" :project="project" :active-source-id="activeSoftSourceId" :initial-section="settingsSection" @saved="handleProjectSaved" @close="closeSettingsTab" />
      <ProjectsView v-else-if="projectManagementVisible" embedded @open-project="openManagedProject" />
      <FlowsView v-else-if="flowsVisible" embedded :id="String(projectId)" />
      <main v-else v-loading="loadingDocument" class="endpoint-canvas">
        <el-alert v-if="previewWarning" :title="previewWarning" type="warning" show-icon :closable="false" class="workbench-alert" />
        <el-alert v-if="previewError" :title="previewError" type="error" show-icon :closable="false" class="workbench-alert" />

        <section v-if="activeOperation" class="endpoint-panel">
          <div class="endpoint-head">
            <div>
              <div class="endpoint-title-row">
                <h1 :title="operationTitle(activeOperation)">{{ operationTitle(activeOperation) }}</h1>
                <button
                  v-if="activeOperation.description.trim()"
                  type="button"
                  class="endpoint-description-toggle"
                  :aria-expanded="operationDescriptionExpanded"
                  :title="operationDescriptionExpanded ? '收起接口说明' : '查看接口说明'"
                  :aria-label="operationDescriptionExpanded ? '收起接口说明' : '查看接口说明'"
                  @click="operationDescriptionExpanded = !operationDescriptionExpanded"
                >
                  <HelpCircle :size="16" />
                </button>
              </div>
              <p v-if="operationDescriptionExpanded && activeOperation.description.trim()" class="endpoint-description-detail">
                {{ activeOperation.description }}
              </p>
            </div>
            <div class="endpoint-meta">
              <el-tag v-if="activeRoutePrefix" effect="plain" type="info">{{ activeRoutePrefix }}</el-tag>
              <div class="endpoint-actions" aria-label="接口操作">
                <button
                  type="button"
                  class="endpoint-icon-button"
                  title="复制完整路由"
                  aria-label="复制完整路由"
                  @click="copyText(activeRequestRoute.full)"
                >
                  <Copy :size="15" />
                </button>
                <button
                  type="button"
                  class="endpoint-icon-button"
                  title="重置实例"
                  aria-label="重置实例"
                  @click="resetRequestForm(activeOperation)"
                >
                  <RefreshCw :size="15" />
                </button>
                <button
                  type="button"
                  class="endpoint-icon-button"
                  title="复制 curl"
                  aria-label="复制 curl"
                  @click="copyCurl(activeOperation)"
                >
                  <TerminalSquare :size="15" />
                </button>
              </div>
            </div>
          </div>

          <div class="debug-route endpoint-route-bar" :class="{ 'is-docs-route': workspaceDetailMode === 'docs' }">
            <div class="debug-route-main">
              <span class="method-badge" :class="`method-${activeOperation.method.toLowerCase()}`">{{ activeOperation.method }}</span>
              <code class="debug-route-environment" :title="activeRequestRoute.environment">{{ activeRequestRoute.environment }}</code>
              <code class="debug-route-path" :title="activeRequestRoute.path">{{ activeRequestRoute.path }}</code>
              <el-button v-if="workspaceDetailMode === 'debug'" class="debug-send-button" type="primary" :icon="Send" :loading="activeRequestState?.loading" @click="sendRequest(activeOperation)">
                发送
              </el-button>
            </div>
          </div>

          <el-tabs v-model="workspaceDetailMode" class="endpoint-tabs">
            <el-tab-pane label="文档" name="docs">
              <div class="docs-sections">
                <section class="docs-section-card" :class="{ 'is-collapsed': !requestDocsExpanded }">
                  <header class="docs-section-header">
                    <button
                      type="button"
                      class="docs-section-toggle-hitarea"
                      :aria-label="requestDocsExpanded ? '折叠入参' : '展开入参'"
                      :aria-expanded="requestDocsExpanded"
                      @click="requestDocsExpanded = !requestDocsExpanded"
                    ></button>
                    <div class="docs-section-heading">
                      <h2>请求 Body</h2>
                    </div>
                    <div class="docs-section-actions">
                      <span class="docs-section-summary">
                        {{ formatMediaTypes(activeOperation.requestBodyTypes, '无 Body') }}
                      </span>
                      <span
                        class="docs-collapse-button"
                        aria-hidden="true"
                      >
                        <ChevronDown :size="17" class="docs-collapse-icon" :class="{ 'is-collapsed': !requestDocsExpanded }" />
                      </span>
                    </div>
                  </header>

                  <div v-show="requestDocsExpanded" class="docs-section-body">
                    <section class="docs-structure-column">
                      <div v-if="activeRequestBodySchema" class="schema-model">
                        <el-tree
                          :data="[activeRequestBodySchema]"
                          node-key="id"
                          default-expand-all
                          :expand-on-click-node="false"
                          class="schema-model-tree"
                        >
                          <template #default="{ data }">
                            <div class="schema-model-node" :class="{ 'is-root': data.kind === 'root' }">
                              <el-tooltip :content="data.name" placement="top" :show-after="300">
                                <span class="schema-node-name">{{ data.name }}<em v-if="data.required">*</em></span>
                              </el-tooltip>
                              <el-tooltip :content="schemaNodeTypeLabel(data)" placement="top" :show-after="300">
                                <span class="schema-node-type">{{ schemaNodeTypeLabel(data) }}</span>
                              </el-tooltip>
                              <el-tooltip :content="data.description || '-'" placement="top" :show-after="300" :disabled="!data.description">
                                <span class="schema-node-desc">{{ data.description || '-' }}</span>
                              </el-tooltip>
                            </div>
                          </template>
                        </el-tree>
                      </div>
                      <p v-else class="empty-line">没有 JSON Body 结构。</p>
                    </section>
                  </div>
                </section>

                <section class="docs-section-card" :class="{ 'is-collapsed': !responseDocsExpanded }">
                  <header class="docs-section-header">
                    <button
                      type="button"
                      class="docs-section-toggle-hitarea"
                      :aria-label="responseDocsExpanded ? '折叠出参' : '展开出参'"
                      :aria-expanded="responseDocsExpanded"
                      @click="responseDocsExpanded = !responseDocsExpanded"
                    ></button>
                    <div class="docs-section-heading">
                      <h2>出参</h2>
                    </div>
                    <div class="docs-section-actions">
                      <span v-if="activeResponse" class="docs-section-summary" :title="activeResponse.mediaTypes.join(', ')">{{ formatMediaTypes(activeResponse.mediaTypes) }}</span>
                      <el-select
                        v-if="activeOperation.responses.length > 1"
                        :model-value="activeResponse?.code"
                        size="small"
                        class="response-code-select"
                        aria-label="选择响应状态码"
                        @click.stop
                        @keydown.stop
                        @change="selectActiveResponse"
                      >
                        <el-option
                          v-for="response in activeOperation.responses"
                          :key="response.code"
                          :label="`${response.code} ${response.description || ''}`.trim()"
                          :value="response.code"
                        />
                      </el-select>
                      <span v-else-if="activeResponse" class="response-status-chip" :class="`status-${responseCodeTone(activeResponse.code)}`">{{ activeResponse.code }}</span>
                      <span v-else class="docs-section-summary">没有响应定义</span>
                      <span
                        class="docs-collapse-button"
                        aria-hidden="true"
                      >
                        <ChevronDown :size="17" class="docs-collapse-icon" :class="{ 'is-collapsed': !responseDocsExpanded }" />
                      </span>
                    </div>
                  </header>

                  <div v-show="responseDocsExpanded" class="docs-section-body">
                    <template v-if="activeResponse">
                      <section class="docs-structure-column">
                        <div v-if="activeResponse.description" class="response-description">
                          <span>{{ activeResponse.description }}</span>
                        </div>
                        <div v-if="activeResponse.schema" class="schema-model">
                          <el-tree
                            :data="[activeResponse.schema]"
                            node-key="id"
                            default-expand-all
                            :expand-on-click-node="false"
                            class="schema-model-tree"
                          >
                            <template #default="{ data }">
                              <div class="schema-model-node" :class="{ 'is-root': data.kind === 'root' }">
                                <el-tooltip :content="data.name" placement="top" :show-after="300">
                                  <span class="schema-node-name">{{ data.name }}<em v-if="data.required">*</em></span>
                                </el-tooltip>
                                <el-tooltip :content="schemaNodeTypeLabel(data)" placement="top" :show-after="300">
                                  <span class="schema-node-type">{{ schemaNodeTypeLabel(data) }}</span>
                                </el-tooltip>
                                <el-tooltip :content="data.description || '-'" placement="top" :show-after="300" :disabled="!data.description">
                                  <span class="schema-node-desc">{{ data.description || '-' }}</span>
                                </el-tooltip>
                              </div>
                            </template>
                          </el-tree>
                        </div>
                        <p v-else class="empty-line">没有 JSON Body 结构。</p>
                      </section>

                    </template>
                    <div v-else class="docs-empty-panel docs-empty-panel-wide">当前接口没有响应定义。</div>
                  </div>
                </section>

                <section class="docs-section-card docs-header-card">
                  <header class="docs-section-header docs-section-header-static">
                    <div class="docs-section-heading">
                      <h2>Header 参数</h2>
                    </div>
                  </header>
                  <div class="docs-header-content docs-header-columns">
                    <section class="docs-header-group">
                      <div class="docs-header-group-title">
                        <strong>请求 Header</strong>
                        <span>{{ activeOperation.headerParameters.length }} 项</span>
                      </div>
                      <el-table v-if="activeOperation.headerParameters.length" :data="activeOperation.headerParameters" size="small" table-layout="fixed">
                        <el-table-column prop="name" label="参数名" min-width="100" show-overflow-tooltip />
                        <el-table-column prop="schemaType" label="类型" width="88" show-overflow-tooltip />
                        <el-table-column prop="required" label="必填" width="62">
                          <template #default="{ row }">{{ row.required ? '是' : '否' }}</template>
                        </el-table-column>
                        <el-table-column prop="description" label="描述" min-width="110" show-overflow-tooltip>
                          <template #default="{ row }">{{ row.description || '-' }}</template>
                        </el-table-column>
                      </el-table>
                      <p v-else class="empty-line">没有请求 Header 参数。</p>
                    </section>

                    <section class="docs-header-group">
                      <div class="docs-header-group-title">
                        <strong>响应 Header</strong>
                        <span>{{ activeResponse?.headers.length ?? 0 }} 项</span>
                      </div>
                      <el-table v-if="activeResponse?.headers.length" :data="activeResponse.headers" size="small" table-layout="fixed">
                        <el-table-column prop="name" label="参数名" min-width="120" show-overflow-tooltip />
                        <el-table-column prop="schemaType" label="类型" width="88" show-overflow-tooltip />
                        <el-table-column prop="description" label="描述" min-width="140" show-overflow-tooltip>
                          <template #default="{ row }">{{ row.description || '-' }}</template>
                        </el-table-column>
                      </el-table>
                      <p v-else class="empty-line">没有响应 Header 参数。</p>
                    </section>
                  </div>
                </section>
              </div>
            </el-tab-pane>

            <el-tab-pane v-if="!isDetachedOperation" label="调试" name="debug">
              <section
                ref="debugShellRef"
                class="debug-shell"
                tabindex="0"
                @mousedown.capture="handleDebugShellMouseDown"
                @click.capture="handleDebugShellClick"
                @keydown.capture="handleDebugShellKeydown"
              >
                <div class="debug-grid">
                  <section :key="activeOperation.key" class="debug-editor">
                    <div v-if="activeOperation.pathParameters.length" class="request-input-group">
                      <h3>Path</h3>
                      <div class="request-input-grid">
                        <label v-for="parameter in activeOperation.pathParameters" :key="`path:${parameter.name}`" class="request-field">
                          <span>{{ parameter.name }} <em v-if="parameter.required">*</em></span>
                          <el-input
                            v-model="activeRequestForm.path[parameter.name]"
                            autocomplete="off"
                            :name="requestInputName('path', parameter.name)"
                          />
                        </label>
                      </div>
                    </div>

                    <div class="request-input-group request-header-card">
                      <div class="inline-title">
                        <h3>Header</h3>
                      </div>
                      <div class="request-input-grid">
                        <label v-for="parameter in activeDebugHeaderParameters" :key="`header:${parameter.name}`" class="request-field">
                          <span>{{ parameter.name }} <em v-if="parameter.required">*</em></span>
                          <el-input
                            v-model="activeRequestForm.headers[parameter.name]"
                            autocomplete="off"
                            :name="requestInputName('header', parameter.name)"
                          />
                        </label>
                      </div>
                    </div>

                    <div v-if="activeOperation.queryParameters.length" class="request-input-group">
                      <h3>Query</h3>
                      <div class="request-input-grid">
                        <label v-for="parameter in activeOperation.queryParameters" :key="`query:${parameter.name}`" class="request-field">
                          <span>{{ parameter.name }} <em v-if="parameter.required">*</em></span>
                          <el-input
                            v-model="activeRequestForm.query[parameter.name]"
                            autocomplete="off"
                            :name="requestInputName('query', parameter.name)"
                          />
                        </label>
                      </div>
                    </div>

                    <div v-if="activeSupportsRequestBody" class="request-input-group body-json-group">
                      <div class="inline-title">
                        <h3>Body JSON</h3>
                        <el-button link @click="formatActiveBody">格式化</el-button>
                      </div>
                      <BodyJsonEditor v-model="activeRequestForm.body" placeholder="{ }" />
                      <el-alert v-if="bodySyntaxError" :title="bodySyntaxError" type="error" show-icon :closable="false" />
                    </div>

                  </section>

                  <section class="debug-response">
                    <div class="response-preview-header">
                      <strong>响应</strong>
                      <span v-if="activeRequestState?.status" class="response-status-chip" :class="`status-${responseCodeTone(String(activeRequestState.status))}`">
                        {{ activeRequestState.status }}
                      </span>
                    </div>
                    <el-alert v-if="activeRequestState?.error" :title="activeRequestState.error" type="error" show-icon :closable="false" />
                    <pre v-else-if="activeRequestState?.response" class="json-preview light response-body">{{ activeRequestState.response }}</pre>
                    <el-empty v-else description="尚未发送请求" :image-size="72" />
                  </section>
                </div>
              </section>
            </el-tab-pane>
          </el-tabs>

          <div v-if="workspaceDetailMode === 'docs'" ref="jsonExampleDockRef" class="json-example-dock">
            <aside v-if="jsonExampleVisible" class="json-example-flyout" aria-label="JSON 示例">
              <header class="json-example-flyout-head">
                <div class="json-example-switch" role="tablist" aria-label="选择 JSON 示例">
                  <button type="button" :class="{ active: jsonExampleMode === 'request' }" @click="jsonExampleMode = 'request'">请求示例</button>
                  <button type="button" :class="{ active: jsonExampleMode === 'response' }" @click="jsonExampleMode = 'response'">响应示例</button>
                </div>
                <div class="json-example-actions">
                  <button class="endpoint-icon-button" type="button" title="复制当前示例" aria-label="复制当前示例" @click="copyText(currentJsonExample)"><Copy :size="14" /></button>
                  <button class="endpoint-icon-button" type="button" title="关闭 JSON 示例" aria-label="关闭 JSON 示例" @click="jsonExampleVisible = false"><X :size="14" /></button>
                </div>
              </header>
              <pre v-if="currentJsonExample" class="json-preview light">{{ currentJsonExample }}</pre>
              <div v-else class="docs-empty-panel">{{ jsonExampleMode === 'request' ? '当前请求没有 JSON 示例。' : '当前响应没有 JSON 内容。' }}</div>
            </aside>
            <button
              type="button"
              class="json-example-dock-button"
              :class="{ active: jsonExampleVisible }"
              :aria-expanded="jsonExampleVisible"
              :title="jsonExampleVisible ? '收起 JSON 示例' : '打开 JSON 示例'"
              :aria-label="jsonExampleVisible ? '收起 JSON 示例' : '打开 JSON 示例'"
              @click="jsonExampleVisible = !jsonExampleVisible"
            ><FileJson2 :size="17" /></button>
          </div>
        </section>

        <el-empty v-else description="从左侧选择一个接口" :image-size="90" />
      </main>
    </section>

    <el-drawer v-model="configDrawerVisible" title="项目设置" size="min(760px, 100vw)" class="project-settings-drawer">
      <el-tabs v-model="activeConfigTab">
        <el-tab-pane label="环境管理" name="sources">
          <div class="config-toolbar">
            <span aria-hidden="true"></span>
            <div class="toolbar">
              <el-button :icon="RefreshCw" :loading="configSourcesLoading" @click="loadConfigSources">刷新</el-button>
              <el-button type="primary" @click="addDraftSource">
                <Plus :size="16" />
                添加来源
              </el-button>
            </div>
          </div>
          <div class="source-editor-list drawer-source-list source-card-list">
            <div v-for="(source, index) in sourceDrafts" :key="source.localId" class="source-config-card">
              <div class="source-config-card-head">
                <div class="source-config-name">
                  <span>环境名称</span>
                  <el-input v-model="source.name" :placeholder="source.id ? `环境 ${index + 1}` : '添加新环境'" />
                </div>
                <div class="source-config-card-controls">
                  <el-switch v-model="source.enabled" active-text="开启" />
                  <el-button :icon="Minus" title="删除来源" aria-label="删除来源" circle @click="deleteSourceCard(source)" />
                </div>
              </div>
              <div class="source-config-card-body">
                <label class="source-config-field">
                  <span>API 文档 URL</span>
                  <el-input v-model="source.url" placeholder="API 文档 URL" />
                </label>
                <label class="source-config-field">
                  <span>Token Header 名称</span>
                  <el-input v-model="source.authHeader" placeholder="例如 ktoken、Authorization" />
                </label>
                <label class="source-config-field">
                  <span>环境类型</span>
                  <el-select v-model="source.sourceType" @change="syncSourceCachePolicy(source)">
                    <el-option label="服务器" value="STABLE" />
                    <el-option label="研发本地" value="DEV" />
                  </el-select>
                </label>
                <label class="source-config-field">
                  <span>缓存策略</span>
                  <el-select v-model="source.cachePolicy">
                    <el-option label="严格实时" value="STRICT" :disabled="source.sourceType === 'DEV'" />
                    <el-option label="失败用缓存" value="FALLBACK" />
                    <el-option label="失败跳过" value="OPTIONAL" />
                  </el-select>
                </label>
                <label class="source-config-field">
                  <span class="source-config-label">
                    权重
                    <el-tooltip content="数字越大，权重越高。" effect="light" placement="top" :show-after="180">
                      <button type="button" class="field-help-icon" aria-label="权重说明">
                        <HelpCircle :size="14" />
                      </button>
                    </el-tooltip>
                  </span>
                  <el-input-number v-model="source.weight" :min="-999" :max="999" controls-position="right" />
                </label>
                <section class="source-authenticator-config">
                  <div class="source-authenticator-head">
                    <div>
                      <strong>认证器</strong>
                      <span>按当前 Swagger 来源获取调试 Token</span>
                    </div>
                    <el-select v-model="source.authenticatorType" class="authenticator-type-select">
                      <el-option label="不启用" value="NONE" />
                      <el-option label="两阶段 SSO" value="SSO_TWO_STEP" />
                    </el-select>
                  </div>
                  <template v-if="source.authenticatorType === 'SSO_TWO_STEP'">
                    <div class="source-authenticator-fields">
                      <label class="source-config-field source-config-field-wide"><span>Session URL</span><el-input v-model="source.ssoSessionUrl" placeholder="https://sso.example.com/session" /></label>
                      <label class="source-config-field source-config-field-wide"><span>Token URL</span><el-input v-model="source.ssoTokenUrl" placeholder="https://sso.example.com/token" /></label>
                      <label class="source-config-field"><span>App ID</span><el-input v-model="source.ssoAppId" placeholder="SSO 应用标识" /></label>
                      <label class="source-config-field"><span>测试账号</span><el-input v-model="source.authenticatorAccount" placeholder="不保存，仅用于连接测试" /></label>
                    </div>
                    <button type="button" class="authenticator-advanced-toggle" :aria-expanded="source.authenticatorAdvancedOpen" @click="source.authenticatorAdvancedOpen = !source.authenticatorAdvancedOpen">
                      <ChevronDown :size="14" :class="{ rotated: source.authenticatorAdvancedOpen }" />
                      高级协议配置
                    </button>
                    <div v-if="source.authenticatorAdvancedOpen" class="source-authenticator-fields advanced">
                      <label class="source-config-field"><span>Session 账号 Query 参数</span><el-input v-model="source.ssoSessionAccountField" placeholder="userId" /></label>
                      <label class="source-config-field"><span>Session App ID Header</span><el-input v-model="source.ssoSessionAppIdField" placeholder="sso_app" /></label>
                      <label class="source-config-field"><span>Session Code 响应路径</span><el-input v-model="source.ssoSessionCodeJsonPath" placeholder="sessionCode 或 data.sessionCode" /></label>
                      <label class="source-config-field"><span>Token Code Query 参数</span><el-input v-model="source.ssoTokenSessionCodeField" placeholder="sessionCode" /></label>
                      <label class="source-config-field"><span>Token App ID Header</span><el-input v-model="source.ssoTokenAppIdField" placeholder="sso_app" /></label>
                      <label class="source-config-field"><span>Token 响应路径</span><el-input v-model="source.ssoTokenJsonPath" placeholder="token 或 data.token" /></label>
                    </div>
                  </template>
                </section>
              </div>
              <div class="source-config-card-footer">
                <div class="source-config-status">
                  <el-tag v-if="source.status === 'ok'" type="success" effect="plain">{{ source.message }}</el-tag>
                  <el-tag v-else-if="source.status === 'warning'" type="warning" effect="plain">{{ source.message }}</el-tag>
                  <el-tag v-else-if="source.status === 'error'" type="danger" effect="plain">{{ source.message }}</el-tag>
                  <el-tag v-else-if="source.status === 'checking'" type="warning" effect="plain">检测中</el-tag>
                </div>
                <div class="source-editor-actions">
                  <el-button v-if="source.authenticatorType === 'SSO_TWO_STEP'" :icon="RefreshCw" :loading="source.status === 'testing-authenticator'" @click="testSourceAuthenticator(source)">保存并测试认证器</el-button>
                  <el-button type="primary" :loading="source.status === 'saving'" @click="saveSourceCard(source)">保存</el-button>
                  <el-button :loading="source.status === 'checking'" @click="checkDraftSource(source)">测试连接</el-button>
                </div>
              </div>
            </div>
            <el-empty v-if="!sourceDrafts.length" description="还没有绑定 Swagger 地址" />
          </div>
        </el-tab-pane>
        <el-tab-pane label="请求过滤" name="headers">
          <RequestFilterTable v-model="requestFilterDraft" :preview="previewRequestFilter" />
          <div class="header-filter-actions">
            <el-button type="primary" @click="saveRequestFilters">保存请求过滤</el-button>
          </div>
        </el-tab-pane>
        <el-tab-pane label="鉴权配置" name="tokens">
          <div class="token-env-toolbar">
            <el-select v-model="tokenEditingSourceId" class="environment-select" @change="loadTokenProfilesForEditing">
              <el-option v-for="source in enabledSources" :key="source.id" :label="source.name" :value="String(source.id)" />
            </el-select>
            <el-select v-model="tokenImportSourceId" class="environment-select" placeholder="从其他环境导入">
              <el-option v-for="source in enabledSources.filter((item) => String(item.id) !== tokenEditingSourceId)" :key="source.id" :label="source.name" :value="String(source.id)" />
            </el-select>
            <el-button @click="importTokensFromSource">导入</el-button>
            <el-button type="primary" @click="addTokenProfile('BOUND')">
              <Plus :size="16" />
              绑定模式
            </el-button>
            <el-tooltip :disabled="tokenEditingSourceAuthenticatorEnabled" content="请先在当前 Swagger 来源中启用并配置两阶段 SSO" effect="light" placement="bottom">
              <span>
                <el-button type="primary" :disabled="!tokenEditingSourceAuthenticatorEnabled" @click="addTokenProfile('AUTHENTICATOR')">
                  <RefreshCw :size="16" />
                  认证器模式
                </el-button>
              </span>
            </el-tooltip>
          </div>
          <div class="token-editor-list drawer-token-list token-card-list">
            <div v-for="profile in tokenProfiles" :key="profile.id" class="source-config-card token-config-card" :class="{ 'is-active': profile.id === activeTokenId }">
              <div class="source-config-card-head">
                <div class="source-config-name token-config-name">
                  <span>用户对象</span>
                  <el-input
                    v-model="profile.name"
                    autocomplete="off"
                    :name="`token-profile-name-${profile.id}`"
                    placeholder="例如默认角色、门诊医生、质控账号"
                  />
                </div>
                <div class="source-config-card-controls token-config-card-controls">
                  <el-tag :type="profile.mode === 'AUTHENTICATOR' ? 'success' : 'info'" effect="plain">{{ tokenModeLabel(profile.mode) }}</el-tag>
                  <el-tag v-if="profile.id === activeTokenId" type="primary" effect="plain">当前使用</el-tag>
                  <el-button :icon="Minus" title="移除 Token" aria-label="移除 Token" circle @click="removeTokenProfile(profile)" />
                </div>
              </div>
              <div class="source-config-card-body token-config-card-body">
                <label class="source-config-field">
                  <span>Token Header 名称</span>
                  <el-input
                    v-model="profile.header"
                    autocomplete="off"
                    :name="`token-profile-header-${profile.id}`"
                    placeholder="例如 Authorization、Ktoken、Access-Token"
                  />
                </label>
                <label v-if="profile.mode === 'AUTHENTICATOR'" class="source-config-field">
                  <span>授权账号</span>
                  <el-input
                    v-model="profile.account"
                    autocomplete="off"
                    :name="`token-profile-account-${profile.id}`"
                    placeholder="输入 SSO 授权账号"
                  />
                </label>
                <label class="source-config-field">
                  <span>Token 值</span>
                  <el-input
                    v-model="profile.token"
                    type="text"
                    autocomplete="off"
                    :disabled="profile.mode === 'AUTHENTICATOR'"
                    :name="`token-profile-value-${profile.id}`"
                    :input-style="tokenInputStyle(profile.id)"
                    :placeholder="profile.mode === 'AUTHENTICATOR' ? '点击刷新从认证器获取 Token' : '输入当前角色对应的 Token 值'"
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
                </label>
              </div>
              <div class="source-config-card-footer token-config-card-footer">
                <div class="source-config-status">
                  <span class="muted">{{ tokenProfileMeta(profile) }}</span>
                </div>
                <div class="source-editor-actions">
                  <el-button
                    v-if="profile.mode === 'AUTHENTICATOR'"
                    :icon="RefreshCw"
                    :loading="profile.status === 'refreshing'"
                    @click="refreshAuthenticatorToken(profile)"
                  >
                    刷新 Token
                  </el-button>
                  <el-button type="primary" :icon="Check" @click="saveTokenProfile(profile)">保存用户对象</el-button>
                </div>
              </div>
            </div>
            <el-empty v-if="!tokenProfiles.length" description="还没有 Token 用户对象" />
          </div>
        </el-tab-pane>
      </el-tabs>
      <template #footer>
        <div class="drawer-footer">
          <el-button @click="configDrawerVisible = false">关闭</el-button>
        </div>
      </template>
    </el-drawer>

    <el-drawer v-model="jsonDrawerVisible" title="Swagger JSON" size="680px">
      <div class="json-route-list">
        <div class="json-route-card json-route-meta-card">
          <strong>当前后端服务</strong>
          <code>{{ apiOrigin() }}</code>
          <p class="json-route-note">以下 Swagger JSON 均由当前后端服务实时拉取并返回，不单独落库，也不走 Redis 缓存。</p>
        </div>
        <div v-for="source in enabledSources" :key="source.id" class="json-route-card">
          <div class="json-route-item">
            <div class="json-route-item-main">
              <strong>{{ source.name }} Swagger2 原始 JSON</strong>
              <code>GET {{ swagger2JsonUrl(source.id) }}</code>
            </div>
            <el-button :icon="Copy" @click="copyText(swagger2JsonUrl(source.id))">复制</el-button>
          </div>
          <div class="json-route-item">
            <div class="json-route-item-main">
              <strong>{{ source.name }} Swagger3 转换 JSON</strong>
              <code>GET {{ swagger3JsonUrl(source.id) }}</code>
            </div>
            <el-button :icon="Copy" @click="copyText(swagger3JsonUrl(source.id))">复制</el-button>
          </div>
        </div>
      </div>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { ElMessage, ElMessageBox } from 'element-plus';
import {
  Check,
  BriefcaseBusiness,
  ChevronsDownUp,
  ChevronDown,
  ChevronsUpDown,
  Copy,
  ExternalLink,
  Eye,
  EyeOff,
  FileJson2,
  HelpCircle,
  LocateFixed,
  Minus,
  PanelBottom,
  PanelRight,
  Pin,
  Plus,
  RefreshCw,
  Search,
  Send,
  Settings,
  TerminalSquare,
  X
} from 'lucide-vue-next';
import { api, type Project, type SwaggerSource } from '../api/client';
import BodyJsonEditor from '../components/BodyJsonEditor.vue';
import { readJsonStorage, writeJsonStorage } from '../utils/browserCache';
import { formatDateTime } from '../utils/dateTime';
import { createUuid } from '../utils/uuid';
import { openOperationWindow } from '../utils/projectWindows';
import SettingsWorkspace from '../components/SettingsWorkspace.vue';
import ProjectsView from './ProjectsView.vue';
import FlowsView from './FlowsView.vue';
import RequestFilterTable from '../components/RequestFilterTable.vue';
import {
  filterBodyValue,
  filterHeaderName,
  filterSchemaNode,
  hasFilterTarget,
  normalizeRequestFilters,
  parseRequestFilters,
  readFilterTarget,
  serializeRequestFilters,
  type RequestFilter
} from '../utils/requestFilters';

const props = defineProps<{ id: string }>();
const route = useRoute();
const router = useRouter();
const detailModeStorageKey = `swagger-translation:detail-mode:${route.params.id || 'workspace'}`;
const workbenchCacheVersion = 1;
const isDetachedOperation = computed(() => typeof route.query.detachedOperation === 'string' && Boolean(route.query.detachedOperation));

interface TokenProfile {
  id: string;
  name: string;
  header: string;
  token: string;
  mode: 'BOUND' | 'AUTHENTICATOR';
  account?: string;
  refreshedAt?: string;
  status?: 'refreshing';
}

interface SourceDraft {
  localId: string;
  id?: number;
  name: string;
  url: string;
  authHeader: string;
  sourceType: 'STABLE' | 'DEV';
  cachePolicy: 'STRICT' | 'FALLBACK' | 'OPTIONAL';
  authenticatorType: 'NONE' | 'SSO_TWO_STEP';
  ssoSessionUrl: string;
  ssoTokenUrl: string;
  ssoAppId: string;
  ssoSessionAccountField: string;
  ssoSessionAppIdField: string;
  ssoSessionCodeJsonPath: string;
  ssoTokenSessionCodeField: string;
  ssoTokenAppIdField: string;
  ssoTokenJsonPath: string;
  authenticatorAccount: string;
  authenticatorAdvancedOpen: boolean;
  enabled: boolean;
  weight: number;
  status?: 'checking' | 'saving' | 'testing-authenticator' | 'ok' | 'warning' | 'error';
  message?: string;
}

interface ApiParameter {
  name: string;
  in: string;
  required: boolean;
  description: string;
  schemaType: string;
}

interface ApiResponse {
  code: string;
  description: string;
  mediaTypes: string[];
  headers: ApiParameter[];
  schema: SchemaNode | null;
  example: unknown;
  hasContent: boolean;
}

interface SchemaNode {
  id: string;
  name: string;
  path: string;
  type: string;
  description: string;
  required: boolean;
  kind: 'root' | 'field';
  children?: SchemaNode[];
}

interface ApiOperation {
  key: string;
  aggregateKey: string;
  path: string;
  method: string;
  summary: string;
  description: string;
  operationId: string;
  tags: string[];
  parameters: ApiParameter[];
  pathParameters: ApiParameter[];
  queryParameters: ApiParameter[];
  headerParameters: ApiParameter[];
  requestBodyTypes: string[];
  requestBodySchema: SchemaNode | null;
  requestBodyExample: unknown;
  responses: ApiResponse[];
  sourceId: string;
  sourceName: string;
  sourceIds: string[];
  sourceWeight: number;
}

interface RequestForm {
  path: Record<string, string>;
  query: Record<string, string>;
  headers: Record<string, string>;
  body: string;
}

interface RequestState {
  loading: boolean;
  status?: number;
  response?: string;
  error?: string;
}

interface RequestUrlParts {
  full: string;
  environment: string;
  path: string;
}

interface SourceSnapshot {
  id: string;
  name: string;
  weight: number;
}

interface OpenTabState {
  key: string;
  aggregateKey: string;
  method: string;
  title: string;
  documentSourceId: string;
  softSourceId: string;
  /** Legacy per-tab mode retained only to migrate existing workbench caches. */
  detailMode: 'docs' | 'debug';
  pinned?: boolean;
}

interface TabContextMenuState {
  visible: boolean;
  x: number;
  y: number;
  tabKey: string;
  tabIndex: number;
}

interface TabTooltipRow {
  label: string;
  value: string;
}

interface OperationCompatibility {
  matches: boolean;
  missingPathParameters: string[];
  missingQueryParameters: string[];
  missingHeaderParameters: string[];
  missingBody: boolean;
}

interface WorkbenchCache {
  version: number;
  detailMode?: 'docs' | 'debug';
  workspaceDefaultSourceId: string;
  activeOperationKey: string;
  activeOperationAggregateKey: string;
  openTabs: OpenTabState[];
  operationSearchKeyword: string;
  collapsedGroups: string[];
  requestForms: Record<string, RequestForm>;
}

const projectId = computed(() => Number(props.id));
const sidebarWidth = ref(readSidebarWidth());
const sidebarResizing = ref(false);
const project = ref<Project | null>(null);
const runtimeListenPort = ref(7363);
const sources = ref<SwaggerSource[]>([]);
const sourceDocuments = ref<Record<string, Record<string, unknown>>>({});
const previewError = ref('');
const previewWarning = ref('');
const loadingDocument = ref(false);
const workspaceDefaultSourceId = ref('');
const activeOperationKey = ref('');
const openTabs = ref<OpenTabState[]>([]);
const openTabsViewportRef = ref<HTMLElement | null>(null);
const tabContextMenuRef = ref<HTMLElement | null>(null);
const tabContextMenu = ref<TabContextMenuState>({ visible: false, x: 0, y: 0, tabKey: '', tabIndex: 0 });
const openTabsScrollLeft = ref(0);
const openTabsScrollWidth = ref(0);
const openTabsClientWidth = ref(0);
const openTabsScrollbarVisible = ref(false);
const openTabsScrollbarDragging = ref(false);
const openTabsDropdownVisible = ref(false);
const openTabsSearchKeyword = ref('');
const defaultDetailMode = ref<'docs' | 'debug'>(readStoredDetailMode());
const operationDescriptionExpanded = ref(false);
const operationSearchKeyword = ref('');
const searchSuggestionsOpen = ref(false);
const operationTreeRef = ref<HTMLElement | null>(null);
const operationSuggestionLimit = 10;
const collapsedGroups = ref<Set<string>>(new Set());
const requestDocsExpanded = ref(true);
const responseDocsExpanded = ref(true);
const jsonExampleVisible = ref(false);
const jsonExampleMode = ref<'request' | 'response'>('request');
const jsonExampleDockRef = ref<HTMLElement | null>(null);
const selectedResponseCodes = ref<Record<string, string>>({});
const requestForms = ref<Record<string, RequestForm>>({});
const requestStates = ref<Record<string, RequestState>>({});
const bodySyntaxError = ref('');
const tokenProfiles = ref<TokenProfile[]>([]);
const activeTokenId = ref('');
const tokenEditingSourceId = ref('');
const tokenImportSourceId = ref('');
const configDrawerVisible = ref(false);
const settingsVisible = ref(false);
const settingsTabOpen = ref(false);
const projectManagementVisible = ref(false);
const projectManagementTabOpen = ref(false);
const flowsVisible = ref(false);
const flowsTabOpen = ref(false);
const settingsSection = ref<'base' | 'app' | 'environment' | 'headers' | 'auth' | 'swagger'>('base');
const jsonDrawerVisible = ref(false);
const activeConfigTab = ref('sources');
const configSourcesLoading = ref(false);
const sourceDrafts = ref<SourceDraft[]>([]);
const requestFilters = ref<RequestFilter[]>([]);
const requestFilterDraft = ref<RequestFilter[]>([]);
const debugShellRef = ref<HTMLElement | null>(null);
const visibleTokenIds = ref<Record<string, boolean>>({});
const httpMethods = ['get', 'post', 'put', 'delete', 'patch', 'head', 'options', 'trace'];
const pendingWorkbenchCache = ref<WorkbenchCache | null>(null);
const sourceHeartbeatLoading = ref(false);
const workbenchCacheHydrated = ref(false);
let workbenchCacheWriteTimer: number | null = null;
const scrollbarHideTimers = new Map<HTMLElement, number>();
let openTabsResizeObserver: ResizeObserver | null = null;
let openTabsScrollHideTimer: number | null = null;
let openTabsDragState: { trackRect: DOMRect; thumbOffsetPx: number } | null = null;

const enabledSources = computed(() => sources.value.filter((source) => source.enabled));
const sourceById = computed(() => new Map(enabledSources.value.map((source) => [String(source.id), source])));
const tokenEditingSourceAuthenticatorEnabled = computed(() =>
  sourceById.value.get(tokenEditingSourceId.value)?.authenticatorType === 'SSO_TWO_STEP'
);
const activeToken = computed(() => tokenProfiles.value.find((item) => item.id === activeTokenId.value) ?? tokenProfiles.value[0]);
const activeTab = computed(() => openTabs.value.find((tab) => tab.key === activeOperationKey.value) ?? null);
const filteredOpenTabs = computed(() => {
  const keyword = normalizeSearch(openTabsSearchKeyword.value);
  if (!keyword) return orderedOpenTabs.value;
  return orderedOpenTabs.value.filter((tab) => normalizeSearch(`${tab.method} ${tab.title}`).includes(keyword));
});
const orderedOpenTabs = computed(() => [...openTabs.value].sort((left, right) => Number(Boolean(right.pinned)) - Number(Boolean(left.pinned))));
const hasOpenTabsOverflow = computed(() => openTabsScrollWidth.value > openTabsClientWidth.value + 1);
const openTabsScrollIndicatorStyle = computed(() => {
  const scrollWidth = openTabsScrollWidth.value;
  const clientWidth = openTabsClientWidth.value;
  const maxScrollLeft = Math.max(0, scrollWidth - clientWidth);
  const thumbWidth = scrollWidth > 0 ? Math.min(100, Math.max(12, (clientWidth / scrollWidth) * 100)) : 100;
  const travel = Math.max(0, 100 - thumbWidth);
  const left = maxScrollLeft > 0 ? (openTabsScrollLeft.value / maxScrollLeft) * travel : 0;
  return { left: `${left}%`, width: `${thumbWidth}%` };
});
const tabContextMenuTab = computed(() => openTabs.value.find((tab) => tab.key === tabContextMenu.value.tabKey) ?? null);
const workspaceDetailMode = computed({
  get: () => isDetachedOperation.value ? 'docs' : defaultDetailMode.value,
  set: (value: 'docs' | 'debug') => {
    if (!isDetachedOperation.value) defaultDetailMode.value = value;
  }
});
const baseAccessSourceId = computed({
  get: () => workspaceDefaultSourceId.value || String(enabledSources.value[0]?.id ?? ''),
  set: (value: string) => {
    workspaceDefaultSourceId.value = value;
  }
});
const baseAccessSource = computed(() => sourceById.value.get(baseAccessSourceId.value) ?? enabledSources.value[0]);
const activeSoftSourceId = computed(() => activeTab.value?.softSourceId || workspaceDefaultSourceId.value || String(enabledSources.value[0]?.id ?? ''));
const activeDocumentSourceId = computed(() => activeTab.value?.documentSourceId || activeSoftSourceId.value);
const activeAccessSource = computed(() => sourceById.value.get(activeSoftSourceId.value) ?? enabledSources.value[0]);
const activeOperation = computed(() => {
  if (!activeOperationKey.value) {
    return null;
  }
  if (activeTab.value) {
    return findOperationVariant(activeTab.value.aggregateKey, activeTab.value.documentSourceId)
      ?? apiOperations.value.find((operation) => operation.key === activeOperationKey.value)
      ?? null;
  }
  return apiOperations.value.find((operation) => operation.key === activeOperationKey.value) ?? null;
});
watch(() => activeOperation.value?.aggregateKey, () => {
  operationDescriptionExpanded.value = false;
  jsonExampleVisible.value = false;
  jsonExampleMode.value = 'request';
});
const activeAggregateOperation = computed(() => {
  const aggregateKey = activeTab.value?.aggregateKey || activeOperation.value?.aggregateKey;
  if (!aggregateKey) {
    return null;
  }
  return apiOperations.value.find((operation) => operation.aggregateKey === aggregateKey) ?? activeOperation.value;
});
const activeDebugHeaderParameters = computed(() => mergeHeaderParameters(activeOperation.value?.headerParameters ?? [], activeToken.value?.header));
const activeRequestForm = computed(() => activeOperation.value ? requestForm(activeOperation.value) : emptyRequestForm());
const activeRequestState = computed(() => activeOperation.value ? requestStates.value[activeOperation.value.key] : undefined);
const activeRequestRoute = computed(() => activeOperation.value ? requestUrlParts(activeOperation.value, true) : emptyRequestUrlParts());
const activeSupportsRequestBody = computed(() => supportsRequestBody(activeOperation.value?.method));
const activeBodyExample = computed(() => JSON.stringify(filterBodyValue(activeOperation.value?.requestBodyExample ?? {}, requestFilters.value), null, 2));
const activeRequestBodySchema = computed(() => filterSchemaNode(activeOperation.value?.requestBodySchema ?? null, requestFilters.value));
const activeResponse = computed(() => {
  const operation = activeOperation.value;
  if (!operation?.responses.length) {
    return null;
  }
  const selectedCode = selectedResponseCodes.value[operation.key];
  return operation.responses.find((response) => response.code === selectedCode)
    ?? operation.responses.find((response) => /^2\d\d$/.test(response.code))
    ?? operation.responses[0];
});
const activeResponseExample = computed(() => JSON.stringify(activeResponse.value?.example ?? {}, null, 2));
const currentJsonExample = computed(() => jsonExampleMode.value === 'request'
  ? activeBodyExample.value
  : activeResponse.value?.hasContent ? activeResponseExample.value : '');
watch(orderedOpenTabs, () => {
  nextTick(updateOpenTabsScrollMetrics);
}, { deep: true });
watch(openTabsViewportRef, (element, previousElement) => {
  if (previousElement) openTabsResizeObserver?.unobserve(previousElement);
  if (element) openTabsResizeObserver?.observe(element);
  nextTick(updateOpenTabsScrollMetrics);
}, { flush: 'post' });
const activeRoutePrefix = computed(() => resolveRoutePrefixForOperation(activeOperation.value, activeAccessSource.value));
const sourceOperations = computed<Record<string, ApiOperation[]>>(() => {
  const entries = Object.entries(sourceDocuments.value).map(([sourceId, document]) => {
    const source = sourceById.value.get(sourceId);
    return [sourceId, readOperations(document, source)] as const;
  });
  return Object.fromEntries(entries);
});

const apiOperations = computed<ApiOperation[]>(() => {
  const aggregated = new Map<string, ApiOperation>();
  for (const source of enabledSources.value) {
    const sourceId = String(source.id);
    const operations = sourceOperations.value[sourceId] ?? [];
    for (const operation of operations) {
      const existing = aggregated.get(operation.aggregateKey);
      if (!existing || operation.sourceWeight > existing.sourceWeight) {
        aggregated.set(operation.aggregateKey, {
          ...operation,
          sourceIds: uniqueStrings([...(existing?.sourceIds ?? []), ...operation.sourceIds])
        });
      } else if (existing) {
        existing.sourceIds = uniqueStrings([...existing.sourceIds, sourceId]);
      }
    }
  }
  return Array.from(aggregated.values());
});

const filteredOperations = computed(() => {
  const keyword = normalizeSearch(operationSearchKeyword.value);
  const compactKeyword = compactSearchToken(keyword);
  return apiOperations.value.filter((operation) => {
    if (!keyword) {
      return true;
    }
    return [
      operation.path,
      operation.summary,
      operation.description,
      operation.operationId,
      operation.sourceName,
      operation.tags.join(' ')
    ].some((value) => matchesSearchKeyword(value, keyword, compactKeyword));
  });
});

const operationGroups = computed(() => {
  const groups = new Map<string, ApiOperation[]>();
  for (const operation of filteredOperations.value) {
    const groupName = operation.tags[0] || '未分组';
    groups.set(groupName, [...(groups.get(groupName) ?? []), operation]);
  }
  return Array.from(groups.entries()).map(([name, operations]) => ({ name, operations }));
});

const showOperationSuggestions = computed(() =>
  searchSuggestionsOpen.value && Boolean(normalizeSearch(operationSearchKeyword.value))
);
const operationSuggestionItems = computed(() => filteredOperations.value.slice(0, operationSuggestionLimit));

const allGroupsCollapsed = computed(() =>
  operationGroups.value.length > 0 && operationGroups.value.every((group) => collapsedGroups.value.has(group.name))
);

function sortSourcesByWeight<T extends { weight?: number | null; name?: string | null; id?: number }>(items: T[]) {
  return [...items].sort((a, b) => {
    const weightDiff = (b.weight ?? 0) - (a.weight ?? 0);
    if (weightDiff !== 0) {
      return weightDiff;
    }
    const nameDiff = (a.name ?? '').localeCompare(b.name ?? '', 'zh-CN');
    if (nameDiff !== 0) {
      return nameDiff;
    }
    return (a.id ?? 0) - (b.id ?? 0);
  });
}

function workbenchCacheStorageKey(projectIdValue: number) {
  return `swagger-translation:workbench:${projectIdValue}`;
}

function readWorkbenchCache(projectIdValue: number) {
  const cache = readJsonStorage<WorkbenchCache | null>(workbenchCacheStorageKey(projectIdValue), null);
  return cache?.version === workbenchCacheVersion ? cache : null;
}

function schedulePersistWorkbenchCache() {
  if (!workbenchCacheHydrated.value) {
    return;
  }
  if (workbenchCacheWriteTimer !== null) {
    window.clearTimeout(workbenchCacheWriteTimer);
  }
  workbenchCacheWriteTimer = window.setTimeout(() => {
    persistWorkbenchCache();
    workbenchCacheWriteTimer = null;
  }, 160);
}

function handleJsonExampleOutsidePointer(event: PointerEvent) {
  const dock = jsonExampleDockRef.value;
  if (jsonExampleVisible.value && dock && event.target instanceof Node && !dock.contains(event.target)) {
    jsonExampleVisible.value = false;
  }
}

function persistWorkbenchCache() {
  if (!projectId.value || !workbenchCacheHydrated.value) {
    return;
  }
  const key = workbenchCacheStorageKey(projectId.value);
  const openTabKeys = new Set(openTabs.value.map((tab) => tab.key));
  const cachedForms = Object.fromEntries(
    Object.entries(requestForms.value).filter(([operationKey]) => openTabKeys.has(operationKey))
  );
  writeJsonStorage(key, {
    version: workbenchCacheVersion,
    detailMode: defaultDetailMode.value,
    workspaceDefaultSourceId: baseAccessSourceId.value,
    activeOperationKey: activeOperationKey.value,
    activeOperationAggregateKey: activeTab.value?.aggregateKey ?? activeOperation.value?.aggregateKey ?? '',
    openTabs: openTabs.value,
    operationSearchKeyword: operationSearchKeyword.value,
    collapsedGroups: Array.from(collapsedGroups.value),
    requestForms: cachedForms
  } satisfies WorkbenchCache);
}

function applyWorkbenchCacheBasics(cache: WorkbenchCache | null) {
  if (!cache) {
    return;
  }
  const legacyActiveMode = cache.openTabs?.find((tab) => tab.aggregateKey === cache.activeOperationAggregateKey)?.detailMode;
  defaultDetailMode.value = cache.detailMode === 'docs' || cache.detailMode === 'debug'
    ? cache.detailMode
    : legacyActiveMode === 'docs' || legacyActiveMode === 'debug'
      ? legacyActiveMode
      : readStoredDetailMode();
  operationSearchKeyword.value = cache.operationSearchKeyword ?? '';
  collapsedGroups.value = new Set(Array.isArray(cache.collapsedGroups) ? cache.collapsedGroups : []);
  workspaceDefaultSourceId.value = normalizeStoredSourceId(cache.workspaceDefaultSourceId);
}

function restoreWorkbenchCache(cache: WorkbenchCache | null) {
  if (!cache) {
    ensureActiveOperation();
    return;
  }
  openTabs.value = restoreOpenTabs(cache.openTabs);
  requestForms.value = restoreRequestForms(cache);
  activeOperationKey.value = resolveRestoredActiveKey(cache);
  if (!activeOperationKey.value && openTabs.value.length) {
    activeOperationKey.value = openTabs.value.at(-1)?.key ?? '';
  }
  if (!activeOperationKey.value) {
    ensureActiveOperation();
  }
  if (activeOperation.value) {
    ensureRequestForm(activeOperation.value);
  }
  syncActiveTokenHeaders();
}

function restoreOpenTabs(tabs: OpenTabState[]) {
  const restoredTabs: OpenTabState[] = [];
  const seenAggregates = new Set<string>();
  for (const tab of tabs) {
    const restored = restoreOpenTab(tab);
    if (!restored || seenAggregates.has(restored.aggregateKey)) {
      continue;
    }
    seenAggregates.add(restored.aggregateKey);
    restoredTabs.push(restored);
  }
  return restoredTabs;
}

function restoreOpenTab(tab: OpenTabState) {
  const preferredOperation = findOperationVariant(tab.aggregateKey, tab.documentSourceId)
    ?? findOperationVariant(tab.aggregateKey, tab.softSourceId)
    ?? apiOperations.value.find((operation) => operation.aggregateKey === tab.aggregateKey)
    ?? null;
  if (!preferredOperation) {
    return null;
  }
  const softSourceVariant = findOperationVariant(tab.aggregateKey, tab.softSourceId);
  return {
    key: preferredOperation.key,
    aggregateKey: preferredOperation.aggregateKey,
    method: preferredOperation.method,
    title: operationTitle(preferredOperation),
    documentSourceId: preferredOperation.sourceId,
    softSourceId: softSourceVariant?.sourceId ?? preferredOperation.sourceId,
    detailMode: tab.detailMode === 'debug' ? 'debug' : 'docs'
  } satisfies OpenTabState;
}

function restoreRequestForms(cache: WorkbenchCache) {
  const restoredForms: Record<string, RequestForm> = {};
  const cachedEntries = Object.entries(cache.requestForms ?? {});
  for (const [key, form] of cachedEntries) {
    const operation = apiOperations.value.find((item) => item.key === key);
    if (!operation) {
      continue;
    }
    restoredForms[operation.key] = normalizeStoredRequestForm(form, operation);
  }
  for (const tab of cache.openTabs ?? []) {
    const restoredTab = openTabs.value.find((item) => item.aggregateKey === tab.aggregateKey);
    const operation = restoredTab ? apiOperations.value.find((item) => item.key === restoredTab.key) : null;
    const cachedForm = cache.requestForms?.[tab.key];
    if (!operation || !cachedForm || restoredForms[operation.key]) {
      continue;
    }
    restoredForms[operation.key] = normalizeStoredRequestForm(cachedForm, operation);
  }
  return restoredForms;
}

function normalizeStoredRequestForm(form: RequestForm, operation: ApiOperation): RequestForm {
  return {
    path: Object.fromEntries(operation.pathParameters.map((parameter) => [parameter.name, form?.path?.[parameter.name] ?? ''])),
    query: Object.fromEntries(operation.queryParameters.map((parameter) => [parameter.name, form?.query?.[parameter.name] ?? ''])),
    headers: Object.fromEntries(
      mergeHeaderParameters(operation.headerParameters, activeToken.value?.header)
        .map((parameter) => {
          const storedKey = findHeaderKey(form?.headers ?? {}, parameter.name) ?? parameter.name;
          return [parameter.name, form?.headers?.[storedKey] ?? ''];
        })
    ),
    body: typeof form?.body === 'string' ? form.body : ''
  };
}

function resolveRestoredActiveKey(cache: WorkbenchCache) {
  const directMatch = openTabs.value.find((tab) => tab.key === cache.activeOperationKey);
  if (directMatch) {
    return directMatch.key;
  }
  if (cache.activeOperationAggregateKey) {
    return openTabs.value.find((tab) => tab.aggregateKey === cache.activeOperationAggregateKey)?.key ?? '';
  }
  return '';
}

function normalizeStoredSourceId(sourceId: string) {
  if (sourceId && enabledSources.value.some((source) => String(source.id) === sourceId)) {
    return sourceId;
  }
  return String(enabledSources.value[0]?.id ?? '');
}

async function loadAll() {
  const [activeProject] = await Promise.all([
    api.getProject(projectId.value)
  ]);
  project.value = activeProject;
  runtimeListenPort.value = (await api.getRuntimeConfig().catch(() => ({ listenPort: 7363 }))).listenPort;
  sources.value = sortSourcesByWeight(await api.listSources(projectId.value));
  pendingWorkbenchCache.value = readWorkbenchCache(projectId.value);
  applyWorkbenchCacheBasics(pendingWorkbenchCache.value);
  workspaceDefaultSourceId.value = normalizeStoredSourceId(workspaceDefaultSourceId.value);
  tokenEditingSourceId.value = activeSoftSourceId.value;
  requestFilters.value = readRequestFilters();
  requestFilterDraft.value = requestFilters.value.map((rule) => ({ ...rule }));
  loadTokenProfiles(activeSoftSourceId.value);
}

async function refreshSourceHeartbeats(showError = true) {
  if (sourceHeartbeatLoading.value || !enabledSources.value.length) {
    return;
  }
  sourceHeartbeatLoading.value = true;
  try {
    sources.value = sortSourcesByWeight(await api.heartbeatSources(projectId.value));
  } catch (error) {
    if (showError) {
      ElMessage.error(errorMessage(error));
    }
  } finally {
    sourceHeartbeatLoading.value = false;
  }
}

async function loadDocument(refresh = false) {
  loadingDocument.value = true;
  previewError.value = '';
  previewWarning.value = '';
  try {
    if (!enabledSources.value.length) {
      sourceDocuments.value = {};
      return;
    }
    const documents = await Promise.all(enabledSources.value.map(async (source) => {
      const document = await api.getSwagger3Json(projectId.value, source.id, refresh);
      return [String(source.id), document] as const;
    }));
    sourceDocuments.value = Object.fromEntries(documents);
    if (refresh) {
      // Refresh returns the cached document even when the remote response is
      // malformed. Reload source metadata so the user can see that fallback.
      sources.value = sortSourcesByWeight(await api.listSources(projectId.value));
    }
    const cachedFailures = sources.value.filter((source) => source.lastFetchStatus === 'FAILED' && source.cachedAt);
    if (cachedFailures.length) {
      previewWarning.value = `${cachedFailures.map((source) => source.name).join('、')}：远端 Swagger 文档格式异常，当前继续使用最近一次缓存`;
    }
    if (pendingWorkbenchCache.value) {
      restoreWorkbenchCache(pendingWorkbenchCache.value);
      pendingWorkbenchCache.value = null;
    } else {
      openTabs.value = restoreOpenTabs(openTabs.value);
      if (activeOperationKey.value && !openTabs.value.some((tab) => tab.key === activeOperationKey.value)) {
        activeOperationKey.value = openTabs.value.at(-1)?.key ?? '';
      }
      ensureActiveOperation();
    }
    workbenchCacheHydrated.value = true;
  } catch (error) {
    previewError.value = errorMessage(error);
  } finally {
    loadingDocument.value = false;
  }
}

function readOperations(document: Record<string, unknown> | null, source?: SwaggerSource): ApiOperation[] {
  const paths = asRecord(document?.paths);
  if (!paths) {
    return [];
  }
  const sourceId = String(source?.id ?? '');
  const sourceName = source?.name ?? '未知来源';
  const sourceWeight = source?.weight ?? 0;
  const operations: ApiOperation[] = [];
  for (const [path, pathItemValue] of Object.entries(paths)) {
    const pathItem = asRecord(pathItemValue);
    if (!pathItem) {
      continue;
    }
    const commonParameters = readParameters(pathItem.parameters);
    for (const method of httpMethods) {
      const operation = asRecord(pathItem[method]);
      if (!operation) {
        continue;
      }
      const parameters = filterHeaderParameters([...commonParameters, ...readParameters(operation.parameters)]);
      const aggregateKey = `${method.toUpperCase()} ${normalizePathForAggregate(path)}`;
      operations.push({
        key: `${sourceId}:${method}:${path}`,
        aggregateKey,
        path,
        method: method.toUpperCase(),
        summary: textValue(operation.summary),
        description: textValue(operation.description),
        operationId: textValue(operation.operationId),
        tags: asArray(operation.tags).map((tag) => String(tag)),
        parameters,
        pathParameters: parameters.filter((parameter) => parameter.in === 'path'),
        queryParameters: parameters.filter((parameter) => parameter.in === 'query'),
        headerParameters: parameters.filter((parameter) => parameter.in === 'header'),
        requestBodyTypes: readRequestBodyTypes(operation.requestBody),
        requestBodySchema: readRequestBodySchema(operation.requestBody, document),
        requestBodyExample: readRequestBodyExample(operation.requestBody, document),
        responses: readResponses(operation.responses, document),
        sourceId,
        sourceName,
        sourceIds: [sourceId],
        sourceWeight
      });
    }
  }
  return operations;
}

function ensureActiveOperation() {
  if (activeOperation.value) {
    return;
  }
  const first = filteredOperations.value[0];
  if (first) {
    openOperation(first);
  }
}

async function changeAccessSource(nextSourceId: string) {
  if (!nextSourceId) {
    return;
  }
  if (!activeOperation.value) {
    workspaceDefaultSourceId.value = nextSourceId;
    tokenEditingSourceId.value = nextSourceId;
    loadTokenProfiles(nextSourceId);
    return;
  }
  const target = findOperationVariant(activeOperation.value.aggregateKey, nextSourceId);
  if (!target) {
    ElMessage.warning('目标环境没有这个接口');
    syncTabSourceSelection();
    return;
  }
  const compatibility = compareOperationCompatibility(activeOperation.value, target);
  if (!compatibility.matches) {
    try {
      await ElMessageBox.confirm(buildCompatibilityMessage(compatibility), '参数不匹配', {
        type: 'warning',
        confirmButtonText: '继续切换',
        cancelButtonText: '取消'
      });
    } catch {
      syncTabSourceSelection();
      return;
    }
  }
  applySoftSourceSwitch(target, nextSourceId);
}

function changeBaseSource(nextSourceId: string) {
  if (!nextSourceId) {
    return;
  }
  void changeAccessSource(nextSourceId);
}

function changeActiveToken() {
  syncActiveTokenHeaders();
}

function selectActiveResponse(code: string) {
  const operation = activeOperation.value;
  if (!operation) {
    return;
  }
  selectedResponseCodes.value = {
    ...selectedResponseCodes.value,
    [operation.key]: code
  };
}

function formatMediaTypes(mediaTypes: string[], emptyLabel = '无') {
  if (!mediaTypes.length) {
    return emptyLabel;
  }
  return Array.from(new Set(mediaTypes.map((mediaType) => mediaType === '*/*' ? '任意媒体类型' : mediaType))).join(', ');
}

function schemaNodeTypeLabel(node: SchemaNode) {
  return node.kind === 'root' && node.children?.length ? '{ }' : node.type;
}

function openOperation(operation: ApiOperation) {
  settingsVisible.value = false;
  projectManagementVisible.value = false;
  const existing = openTabs.value.find((tab) => tab.aggregateKey === operation.aggregateKey);
  const baseSourceId = baseAccessSourceId.value;
  const baseVariant = baseSourceId ? findOperationVariant(operation.aggregateKey, baseSourceId) : null;
  const initialOperation = baseVariant ?? operation;
  const initialSourceId = initialOperation.sourceId;
  if (existing) {
    existing.documentSourceId = initialSourceId;
    existing.softSourceId = initialSourceId;
    existing.key = initialOperation.key;
    existing.method = initialOperation.method;
    existing.title = operationTitle(initialOperation);
    activeOperationKey.value = initialOperation.key;
  } else {
    openTabs.value.push({
      key: initialOperation.key,
      aggregateKey: operation.aggregateKey,
      method: initialOperation.method,
      title: operationTitle(initialOperation),
      documentSourceId: initialSourceId,
      softSourceId: initialSourceId,
      detailMode: defaultDetailMode.value
    });
    activeOperationKey.value = initialOperation.key;
  }
  tokenEditingSourceId.value = activeSoftSourceId.value;
  loadTokenProfiles(activeSoftSourceId.value);
  ensureRequestForm(resolveDisplayedOperation(initialOperation) ?? initialOperation);
}

function openDetachedOperationFromQuery() {
  const aggregateKey = typeof route.query.detachedOperation === 'string' ? route.query.detachedOperation : '';
  if (!aggregateKey) return;
  const operation = apiOperations.value.find((item) => item.aggregateKey === aggregateKey);
  if (operation) openOperation(operation);
}

async function selectOperationSuggestion(operation: ApiOperation) {
  const groupName = operation.tags[0] || '未分组';
  if (collapsedGroups.value.has(groupName)) {
    const next = new Set(collapsedGroups.value);
    next.delete(groupName);
    collapsedGroups.value = next;
  }
  searchSuggestionsOpen.value = false;
  openOperation(operation);
  await nextTick();
  const target = Array.from(operationTreeRef.value?.querySelectorAll<HTMLElement>('[data-operation-key]') ?? [])
    .find((element) => element.dataset.operationKey === operation.key);
  target?.scrollIntoView({ block: 'center', behavior: 'smooth' });
}

async function locateActiveOperation() {
  const current = activeOperation.value;
  if (!current) return;

  const targetOperation = apiOperations.value.find((operation) => operation.aggregateKey === current.aggregateKey);
  if (!targetOperation) {
    ElMessage.info('当前接口不在已启用来源的列表中');
    return;
  }

  searchSuggestionsOpen.value = false;
  operationSearchKeyword.value = '';
  const groupName = targetOperation.tags[0] || '未分组';
  if (collapsedGroups.value.has(groupName)) {
    const next = new Set(collapsedGroups.value);
    next.delete(groupName);
    collapsedGroups.value = next;
  }
  await nextTick();
  const target = Array.from(operationTreeRef.value?.querySelectorAll<HTMLElement>('[data-operation-aggregate-key]') ?? [])
    .find((element) => element.dataset.operationAggregateKey === current.aggregateKey);
  target?.scrollIntoView({ block: 'center', behavior: 'smooth' });
}

function tabTooltipContent(tab: OpenTabState) {
  const operation = tabTooltipOperation(tab);
  return operation?.path
    ? `${tab.method} ${tab.title} · ${operation.path}`
    : `${tab.method} ${tab.title}`;
}

function tabTooltipOperation(tab: OpenTabState) {
  return findOperationVariant(tab.aggregateKey, tab.documentSourceId)
    ?? apiOperations.value.find((item) => item.aggregateKey === tab.aggregateKey);
}

function activateSettingsTab() {
  projectManagementVisible.value = false;
  settingsTabOpen.value = true;
  settingsVisible.value = true;
  closeTabContextMenu();
}

function activateOperationTab(key: string) {
  settingsVisible.value = false;
  projectManagementVisible.value = false;
  activeOperationKey.value = key;
}

function tabTooltipRows(tab: OpenTabState): TabTooltipRow[] {
  const operation = tabTooltipOperation(tab);
  return [
    { label: '接口名称', value: tab.title },
    { label: '请求方式', value: tab.method },
    { label: '路径', value: operation?.path || '-' },
    { label: '分组', value: operation?.tags[0] || '未分组' },
    { label: '来源', value: operation?.sourceName || '未知来源' },
    { label: '接口说明', value: operation?.description?.trim() || '-' }
  ];
}

function updateOpenTabsScrollMetrics() {
  const element = openTabsViewportRef.value;
  if (!element) {
    openTabsScrollLeft.value = 0;
    openTabsScrollWidth.value = 0;
    openTabsClientWidth.value = 0;
    return;
  }
  openTabsScrollLeft.value = element.scrollLeft;
  openTabsScrollWidth.value = element.scrollWidth;
  openTabsClientWidth.value = element.clientWidth;
}

function handleOpenTabsScroll() {
  updateOpenTabsScrollMetrics();
  openTabsScrollbarVisible.value = true;
  if (openTabsScrollHideTimer !== null) {
    window.clearTimeout(openTabsScrollHideTimer);
  }
  openTabsScrollHideTimer = window.setTimeout(() => {
    openTabsScrollbarVisible.value = false;
    openTabsScrollHideTimer = null;
  }, 900);
}

function handleOpenTabsWheel(event: WheelEvent) {
  const element = openTabsViewportRef.value;
  if (!element || !hasOpenTabsOverflow.value) return;
  const delta = Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : event.deltaY;
  if (!delta) return;
  const maxScrollLeft = Math.max(0, element.scrollWidth - element.clientWidth);
  element.scrollLeft = Math.max(0, Math.min(maxScrollLeft, element.scrollLeft + delta));
  event.preventDefault();
  event.stopPropagation();
  handleOpenTabsScroll();
}

function applyOpenTabsScrollbarDrag(clientX: number) {
  const element = openTabsViewportRef.value;
  if (!element || !openTabsDragState) return;
  const maxScrollLeft = Math.max(0, element.scrollWidth - element.clientWidth);
  if (maxScrollLeft <= 1) return;
  const thumbWidthPx = openTabsDragState.trackRect.width * (Number.parseFloat(openTabsScrollIndicatorStyle.value.width) / 100);
  const maxThumbLeft = Math.max(1, openTabsDragState.trackRect.width - thumbWidthPx);
  const nextThumbLeft = Math.max(0, Math.min(maxThumbLeft, clientX - openTabsDragState.trackRect.left - openTabsDragState.thumbOffsetPx));
  element.scrollLeft = (nextThumbLeft / maxThumbLeft) * maxScrollLeft;
  updateOpenTabsScrollMetrics();
}

function handleOpenTabsScrollbarPointerMove(event: PointerEvent) {
  if (!openTabsDragState) return;
  event.preventDefault();
  applyOpenTabsScrollbarDrag(event.clientX);
}

function stopOpenTabsScrollbarDrag() {
  if (!openTabsDragState) return;
  openTabsDragState = null;
  openTabsScrollbarDragging.value = false;
  document.body.style.userSelect = '';
  window.removeEventListener('pointermove', handleOpenTabsScrollbarPointerMove, true);
  window.removeEventListener('pointerup', stopOpenTabsScrollbarDrag, true);
  window.removeEventListener('pointercancel', stopOpenTabsScrollbarDrag, true);
  handleOpenTabsScroll();
}

function startOpenTabsScrollbarDrag(event: PointerEvent) {
  const element = openTabsViewportRef.value;
  const track = event.currentTarget as HTMLElement | null;
  if (!element || !track || !hasOpenTabsOverflow.value) return;
  const trackRect = track.getBoundingClientRect();
  const thumbLeftPx = trackRect.width * (Number.parseFloat(openTabsScrollIndicatorStyle.value.left) / 100);
  const thumbWidthPx = trackRect.width * (Number.parseFloat(openTabsScrollIndicatorStyle.value.width) / 100);
  const pointerX = event.clientX - trackRect.left;
  const insideThumb = pointerX >= thumbLeftPx && pointerX <= thumbLeftPx + thumbWidthPx;
  openTabsDragState = {
    trackRect,
    thumbOffsetPx: insideThumb ? pointerX - thumbLeftPx : thumbWidthPx / 2
  };
  openTabsScrollbarDragging.value = true;
  openTabsScrollbarVisible.value = true;
  document.body.style.userSelect = 'none';
  window.addEventListener('pointermove', handleOpenTabsScrollbarPointerMove, true);
  window.addEventListener('pointerup', stopOpenTabsScrollbarDrag, true);
  window.addEventListener('pointercancel', stopOpenTabsScrollbarDrag, true);
  event.preventDefault();
  applyOpenTabsScrollbarDrag(event.clientX);
}

function openTabContextMenu(event: MouseEvent, tab: OpenTabState, tabIndex: number) {
  event.preventDefault();
  event.stopPropagation();
  tabContextMenu.value = {
    visible: true,
    x: event.clientX,
    y: event.clientY,
    tabKey: tab.key,
    tabIndex
  };
  nextTick(() => {
    const menu = tabContextMenuRef.value;
    if (!menu) return;
    const margin = 8;
    const rect = menu.getBoundingClientRect();
    const x = Math.max(margin, Math.min(tabContextMenu.value.x, window.innerWidth - rect.width - margin));
    const y = Math.max(margin, Math.min(tabContextMenu.value.y, window.innerHeight - rect.height - margin));
    tabContextMenu.value = { ...tabContextMenu.value, x, y };
  });
}

function closeTabContextMenu() {
  if (!tabContextMenu.value.visible) return;
  tabContextMenu.value = { ...tabContextMenu.value, visible: false };
}

function handleTabContextMenuKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') closeTabContextMenu();
}

function handleTabContextMenuViewportChange(event: Event) {
  const target = event.target;
  if (target instanceof Node && tabContextMenuRef.value?.contains(target)) return;
  closeTabContextMenu();
}

function handleTabContextMenuPointerDown(event: PointerEvent) {
  if (!tabContextMenu.value.visible) return;
  const target = event.target;
  if (target instanceof Node && tabContextMenuRef.value?.contains(target)) {
    return;
  }
  if (target instanceof Element && target.closest('[data-open-tab-key]')) {
    return;
  }
  closeTabContextMenu();
}

function runTabContextCommand(command: string) {
  const tab = tabContextMenuTab.value;
  if (!tab) {
    closeTabContextMenu();
    return;
  }
  const tabIndex = tabContextMenu.value.tabIndex;
  closeTabContextMenu();
  void handleTabContextCommand(tab, tabIndex, command);
}

function closeTab(key: string) {
  openTabs.value = openTabs.value.filter((tab) => tab.key !== key);
  if (activeOperationKey.value === key) {
    activeOperationKey.value = openTabs.value.at(-1)?.key ?? '';
  }
}

async function handleTabContextCommand(tab: OpenTabState, tabIndex: number, command: string) {
  const [action] = command.split(':');
  if (action === 'window') {
    const opened = await openOperationWindow(projectId.value, tab.aggregateKey, 'right');
    if (!opened) ElMessage.error('无法打开独立接口窗口');
    return;
  }
  if (action === 'locate') {
    activeOperationKey.value = tab.key;
    await locateActiveOperation();
    return;
  }
  if (action === 'pin') {
    tab.pinned = !tab.pinned;
    return;
  }
  if (action === 'right' || action === 'bottom') {
    const opened = await openOperationWindow(projectId.value, tab.aggregateKey, action === 'right' ? 'right' : 'bottom');
    if (!opened) ElMessage.error('无法拆分接口窗口');
    return;
  }
  if (action === 'close') {
    closeTab(tab.key);
  } else if (action === 'close-others') {
    openTabs.value = openTabs.value.filter((item) => item.key === tab.key || item.pinned);
    activeOperationKey.value = tab.key;
  } else if (action === 'close-left') {
    const retainedKeys = new Set(orderedOpenTabs.value.slice(tabIndex).map((item) => item.key));
    openTabs.value = openTabs.value.filter((item) => retainedKeys.has(item.key) || item.pinned);
  } else if (action === 'close-right') {
    const retainedKeys = new Set(orderedOpenTabs.value.slice(0, tabIndex + 1).map((item) => item.key));
    openTabs.value = openTabs.value.filter((item) => retainedKeys.has(item.key) || item.pinned);
  } else if (action === 'close-all') {
    openTabs.value = openTabs.value.filter((item) => item.pinned);
    activeOperationKey.value = openTabs.value.at(-1)?.key ?? '';
  }
}

async function activateOpenTabFromList(key: string) {
  activateOperationTab(key);
  openTabsDropdownVisible.value = false;
  openTabsSearchKeyword.value = '';
  await nextTick();
  const activeTabElement = openTabsViewportRef.value?.querySelector<HTMLElement>(`[data-open-tab-key="${CSS.escape(key)}"]`);
  activeTabElement?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'smooth' });
}

function handleOpenTabCommand(command: string) {
  if (command === 'close-all') {
    openTabs.value = [];
    activeOperationKey.value = '';
    return;
  }
  if (command === 'close-current' && activeOperationKey.value) {
    closeTab(activeOperationKey.value);
    return;
  }
  if (command === 'close-others' && activeOperationKey.value) {
    const activeTab = openTabs.value.find((tab) => tab.key === activeOperationKey.value);
    openTabs.value = activeTab ? [activeTab] : [];
  }
}

function toggleGroup(name: string) {
  const next = new Set(collapsedGroups.value);
  if (next.has(name)) {
    next.delete(name);
  } else {
    next.add(name);
  }
  collapsedGroups.value = next;
}

function requestUrl(operation: ApiOperation, includeQuery = false) {
  return requestUrlParts(operation, includeQuery).full;
}

function emptyRequestUrlParts(): RequestUrlParts {
  return { full: '', environment: '', path: '/' };
}

function requestUrlParts(operation: ApiOperation, includeQuery = false): RequestUrlParts {
  const source = activeAccessSource.value;
  const root = sourceRequestRoot(source?.url ?? '');
  const path = requestRelativePath(operation, root.pathPrefix, includeQuery);
  const full = joinUrl(root.environment, path);
  return {
    full,
    environment: root.environment.replace(/\/+$/, ''),
    path: path ? (path.startsWith('/') ? path : `/${path}`) : '/'
  };
}

function requestRelativePath(operation: ApiOperation, sourcePathPrefix = '', includeQuery = false) {
  const source = activeAccessSource.value;
  const prefix = resolveRoutePrefixForOperation(operation, source);
  const form = requestForms.value[operation.key];
  const resolvedOperationPath = operation.path.replace(/\{([^}]+)\}/g, (_, name: string) => encodeURIComponent(form?.path[name] || `{${name}}`));
  const path = joinPathSegments(sourcePathPrefix, prefix, resolvedOperationPath);
  if (!includeQuery || !form) {
    return path;
  }
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(form.query)) {
    if (value !== '') {
      query.set(key, value);
    }
  }
  const queryString = query.toString();
  return queryString ? `${path}?${queryString}` : path;
}

function sourceRequestRoot(url: string) {
  try {
    const parsed = new URL(url);
    const suffixes = ['/v2/api-docs', '/v3/api-docs', '/swagger/v1/swagger.json', '/swagger.json', '/api-docs'];
    let path = parsed.pathname;
    const suffix = suffixes.find((item) => path.endsWith(item));
    if (suffix) {
      path = path.slice(0, -suffix.length);
    }
    return {
      environment: parsed.origin,
      pathPrefix: normalizePathPrefix(path)
    };
  } catch {
    const matched = url.trim().match(/^(https?:\/\/[^/]+)(\/.*)?$/i);
    if (matched) {
      return {
        environment: matched[1].replace(/\/+$/, ''),
        pathPrefix: normalizePathPrefix(matched[2] ?? '')
      };
    }
    return {
      environment: url.trim().replace(/\/+$/, ''),
      pathPrefix: ''
    };
  }
}

function joinUrl(baseUrl: string, path: string) {
  if (!baseUrl) {
    return path;
  }
  return `${baseUrl.replace(/\/+$/, '')}/${path.replace(/^\/+/, '')}`;
}

function joinPathSegments(...segments: string[]) {
  return segments.reduce((result, segment) => {
    const normalized = segment.replace(/^\/+|\/+$/g, '');
    if (!normalized) {
      return result;
    }
    return result ? `${result.replace(/\/+$/, '')}/${normalized}` : `/${normalized}`;
  }, '');
}

function normalizePathPrefix(pathname: string) {
  const normalized = pathname.replace(/\/+$/, '');
  return normalized === '/' ? '' : normalized;
}

function requestForm(operation: ApiOperation) {
  ensureRequestForm(operation);
  return requestForms.value[operation.key];
}

function emptyRequestForm(): RequestForm {
  return { path: {}, query: {}, headers: {}, body: '' };
}

function ensureRequestForm(operation: ApiOperation) {
  if (requestForms.value[operation.key]) {
    return;
  }
  const headers = buildInitialHeaders(operation);
  requestForms.value = {
    ...requestForms.value,
    [operation.key]: {
      path: Object.fromEntries(operation.pathParameters.map((parameter) => [parameter.name, ''])),
      query: Object.fromEntries(operation.queryParameters.map((parameter) => [parameter.name, ''])),
      headers,
      body: operation.requestBodyExample ? JSON.stringify(filterBodyValue(operation.requestBodyExample, requestFilters.value), null, 2) : ''
    }
  };
}

function resetRequestForm(operation: ApiOperation) {
  const next = { ...requestForms.value };
  delete next[operation.key];
  requestForms.value = next;
  ensureRequestForm(operation);
}

function formatActiveBody() {
  bodySyntaxError.value = '';
  try {
    activeRequestForm.value.body = activeRequestForm.value.body.trim()
      ? JSON.stringify(JSON.parse(activeRequestForm.value.body), null, 2)
      : '';
  } catch (error) {
    bodySyntaxError.value = errorMessage(error);
  }
}

function focusDebugShell() {
  window.requestAnimationFrame(() => {
    debugShellRef.value?.focus();
  });
}

function isDebugShellFocusSkipTarget(target: HTMLElement) {
  return Boolean(target.closest('input, textarea, button, [role="button"], [role="tab"], a, label, .el-input, .el-textarea, .el-select, .cm-editor, .cm-tooltip'));
}

function isDebugShellSubmitSkipTarget(target: HTMLElement) {
  return Boolean(target.closest('textarea, button, [role="button"], [role="tab"], a, .el-button, .el-select, .el-textarea, .cm-editor, .cm-tooltip'));
}

function handleDebugShellMouseDown(event: MouseEvent) {
  const target = event.target;
  if (!(target instanceof HTMLElement)) {
    return;
  }
  if (isDebugShellFocusSkipTarget(target)) {
    return;
  }
  focusDebugShell();
}

function handleDebugShellClick(event: MouseEvent) {
  const target = event.target;
  if (!(target instanceof HTMLElement)) {
    return;
  }
  if (isDebugShellFocusSkipTarget(target)) {
    return;
  }
  focusDebugShell();
}

function handleDebugShellKeydown(event: KeyboardEvent) {
  if (event.key !== 'Enter' || event.shiftKey || event.ctrlKey || event.altKey || event.metaKey || event.isComposing) {
    return;
  }
  const target = event.target;
  if (!(target instanceof HTMLElement)) {
    return;
  }
  if (isDebugShellSubmitSkipTarget(target)) {
    return;
  }
  if (!activeOperation.value || activeRequestState.value?.loading) {
    return;
  }
  event.preventDefault();
  event.stopPropagation();
  void sendRequest(activeOperation.value);
}

async function sendRequest(operation: ApiOperation) {
  if (!activeAccessSource.value) {
    ElMessage.warning('请选择访问环境');
    return;
  }
  bodySyntaxError.value = '';
  const form = requestForm(operation);
  const includeBody = supportsRequestBody(operation.method);
  if (includeBody && form.body.trim()) {
    try {
      JSON.parse(form.body);
    } catch (error) {
      bodySyntaxError.value = errorMessage(error);
      return;
    }
  }
  requestStates.value = { ...requestStates.value, [operation.key]: { loading: true } };
  try {
    const requestBody = includeBody ? filterRequestBodyText(form.body) : '';
    const response = await api.debugRequest(projectId.value, {
      sourceId: activeAccessSource.value.id,
      method: operation.method,
      path: operation.path.replace(/\{([^}]+)\}/g, (_, name: string) => form.path[name] || `{${name}}`),
      query: form.query,
      headers: normalizeOutgoingHeaders(form.headers),
      body: requestBody
    });
    requestStates.value = {
      ...requestStates.value,
      [operation.key]: { loading: false, status: response.status, response: formatResponseText(response.body ?? '') }
    };
  } catch (error) {
    requestStates.value = { ...requestStates.value, [operation.key]: { loading: false, error: errorMessage(error) } };
  }
}

function buildCurl(operation: ApiOperation) {
  const form = requestForm(operation);
  const parts = [`curl -X ${operation.method} "${requestUrl(operation, true)}"`];
  for (const [key, value] of Object.entries(normalizeOutgoingHeaders(form.headers))) {
    if (value) {
      parts.push(`  -H "${key}: ${value}"`);
    }
  }
  const requestBody = supportsRequestBody(operation.method) ? filterRequestBodyText(form.body) : '';
  if (requestBody.trim()) {
    parts.push(`  -H "Content-Type: application/json"`);
    parts.push(`  --data '${requestBody.replace(/'/g, "'\\''")}'`);
  }
  return parts.join(' \\\n');
}

function supportsRequestBody(method?: string) {
  return !['GET', 'HEAD'].includes((method ?? '').toUpperCase());
}

async function copyCurl(operation: ApiOperation) {
  await copyText(buildCurl(operation));
}

async function copyText(text: string) {
  try {
    if (window.isSecureContext && navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
    } else {
      fallbackCopyText(text);
    }
    ElMessage.success('已复制');
  } catch (error) {
    try {
      fallbackCopyText(text);
      ElMessage.success('已复制');
    } catch {
      console.error('copy failed', error);
      ElMessage.error('复制失败，请手动复制');
    }
  }
}

function fallbackCopyText(text: string) {
  const textarea = document.createElement('textarea');
  textarea.value = text;
  textarea.setAttribute('readonly', 'true');
  textarea.style.position = 'fixed';
  textarea.style.top = '0';
  textarea.style.left = '0';
  textarea.style.opacity = '0';
  document.body.appendChild(textarea);
  textarea.focus();
  textarea.select();
  const copied = document.execCommand('copy');
  document.body.removeChild(textarea);
  if (!copied) {
    throw new Error('document.execCommand(copy) returned false');
  }
}

function openConfigDrawer() {
  activeConfigTab.value = 'sources';
  sourceDrafts.value = sortSourcesByWeight(sources.value).map(toSourceDraft);
  requestFilterDraft.value = requestFilters.value.map((rule) => ({ ...rule }));
  configDrawerVisible.value = true;
}

async function loadConfigSources() {
  configSourcesLoading.value = true;
  try {
    sources.value = sortSourcesByWeight(await api.listSources(projectId.value));
    sourceDrafts.value = sources.value.map(toSourceDraft);
  } finally {
    configSourcesLoading.value = false;
  }
}

function addDraftSource() {
  sourceDrafts.value.push({
    localId: createUuid(),
    name: '',
    url: '',
    authHeader: '',
    sourceType: 'STABLE',
    cachePolicy: 'STRICT',
    authenticatorType: 'NONE',
    ssoSessionUrl: '',
    ssoTokenUrl: '',
    ssoAppId: '',
    ssoSessionAccountField: '',
    ssoSessionAppIdField: '',
    ssoSessionCodeJsonPath: '',
    ssoTokenSessionCodeField: '',
    ssoTokenAppIdField: '',
    ssoTokenJsonPath: '',
    authenticatorAccount: '',
    authenticatorAdvancedOpen: false,
    weight: 0,
    enabled: true
  });
}

function syncSourceCachePolicy(source: SourceDraft) {
  if (source.sourceType === 'DEV' && source.cachePolicy === 'STRICT') {
    source.cachePolicy = 'FALLBACK';
  }
}

function handleWindowAction(event: Event) {
  const command = (event as CustomEvent<string>).detail;
  if (command === 'project-management') openProjectManagementTab();
  if (command === 'flows') openFlowsTab();
  if (command === 'settings') openSettingsPage('base');
  if (command === 'app-settings') openSettingsPage('app');
  if (command === 'environment') openSettingsPage('environment');
  if (command === 'headers') openSettingsPage('headers');
  if (command === 'auth') openSettingsPage('auth');
  if (command === 'swagger-json') openSettingsPage('swagger');
  if (command === 'swagger-json-view') openJsonDrawer();
}

function openSettingsPage(section: typeof settingsSection.value = 'base') {
  projectManagementVisible.value = false;
  settingsSection.value = section;
  settingsTabOpen.value = true;
  settingsVisible.value = true;
}

function openProjectManagementTab() {
  flowsVisible.value = false;
  projectManagementTabOpen.value = true;
  projectManagementVisible.value = true;
  settingsVisible.value = false;
  closeTabContextMenu();
}

function openFlowsTab() {
  projectManagementVisible.value = false;
  settingsVisible.value = false;
  flowsTabOpen.value = true;
  flowsVisible.value = true;
  closeTabContextMenu();
}

function activateFlowsTab() {
  openFlowsTab();
}

function closeFlowsTab() {
  flowsTabOpen.value = false;
  flowsVisible.value = false;
}

function activateProjectManagementTab() {
  openProjectManagementTab();
}

function closeProjectManagementTab() {
  projectManagementTabOpen.value = false;
  projectManagementVisible.value = false;
}

async function openManagedProject(managedProject: Project) {
  if (managedProject.id === Number(props.id)) {
    projectManagementVisible.value = false;
    return;
  }
  await router.push(`/projects/${managedProject.id}`);
}

function closeSettingsTab() {
  settingsTabOpen.value = false;
  settingsVisible.value = false;
}

function handleProjectSaved(nextProject: Project) {
  project.value = nextProject;
}

function handleWindowSourceChange(event: Event) {
  changeBaseSource(String((event as CustomEvent<string>).detail || ''));
}

async function handleSourcesChange() {
  if (!projectId.value) return;
  try {
    sources.value = sortSourcesByWeight(await api.listSources(projectId.value));
    workspaceDefaultSourceId.value = normalizeStoredSourceId(workspaceDefaultSourceId.value);
    tokenEditingSourceId.value = activeSoftSourceId.value;
    loadTokenProfiles(activeSoftSourceId.value);
    await loadDocument(true);
  } catch (error) {
    console.error('Unable to refresh workbench after source settings change', error);
  }
}

function handleWindowTokenChange(event: Event) {
  activeTokenId.value = String((event as CustomEvent<string>).detail || '');
  changeActiveToken();
}

function handleRequestFiltersChange(event: Event) {
  const detail = (event as CustomEvent<RequestFilter[]>).detail;
  if (!Array.isArray(detail)) {
    return;
  }
  requestFilters.value = normalizeRequestFilters(detail);
  requestFilterDraft.value = requestFilters.value.map((rule) => ({ ...rule }));
  applyRequestFiltersToForms();
  void loadDocument(false);
}

function sourceAuthenticatorPayload(source: SourceDraft) {
  return {
    authenticatorType: source.authenticatorType,
    ssoSessionUrl: source.ssoSessionUrl.trim(),
    ssoTokenUrl: source.ssoTokenUrl.trim(),
    ssoAppId: source.ssoAppId.trim(),
    ssoSessionAccountField: source.ssoSessionAccountField.trim(),
    ssoSessionAppIdField: source.ssoSessionAppIdField.trim(),
    ssoSessionCodeJsonPath: source.ssoSessionCodeJsonPath.trim(),
    ssoTokenSessionCodeField: source.ssoTokenSessionCodeField.trim(),
    ssoTokenAppIdField: source.ssoTokenAppIdField.trim(),
    ssoTokenJsonPath: source.ssoTokenJsonPath.trim()
  };
}

function sourcePayload(source: SourceDraft) {
  return {
    name: source.name.trim(),
    url: source.url.trim(),
    authHeader: source.authHeader.trim(),
    enabled: source.enabled,
    weight: source.weight,
    sourceType: source.sourceType,
    cachePolicy: source.cachePolicy,
    ...sourceAuthenticatorPayload(source)
  };
}

function validateSourceAuthenticator(source: SourceDraft) {
  if (source.authenticatorType !== 'SSO_TWO_STEP') {
    return true;
  }
  if (!source.ssoSessionUrl.trim() || !source.ssoTokenUrl.trim() || !source.ssoAppId.trim()) {
    ElMessage.warning('请完整填写 Session URL、Token URL 和 App ID');
    return false;
  }
  for (const [label, value] of [['Session URL', source.ssoSessionUrl], ['Token URL', source.ssoTokenUrl]] as const) {
    try {
      const url = new URL(value);
      if (!['http:', 'https:'].includes(url.protocol)) {
        throw new Error('unsupported protocol');
      }
    } catch {
      ElMessage.warning(`${label} 不是有效的 HTTP(S) 地址`);
      return false;
    }
  }
  return true;
}

async function testSourceAuthenticator(source: SourceDraft) {
  if (!source.id) {
    ElMessage.warning('请先保存 Swagger 来源，再测试认证器');
    return;
  }
  if (!validateSourceAuthenticator(source)) {
    return;
  }
  const account = source.authenticatorAccount.trim();
  if (!account) {
    ElMessage.warning('请填写测试账号');
    return;
  }
  source.status = 'testing-authenticator';
  source.message = '保存并测试认证器';
  try {
    const document = await api.inspectSource(projectId.value, {
      name: source.name.trim(),
      url: source.url.trim(),
      authHeader: source.authHeader.trim(),
      weight: source.weight,
      sourceType: source.sourceType,
      cachePolicy: source.cachePolicy,
      ...sourceAuthenticatorPayload(source)
    });
    const overlap = evaluateSourceOverlap(document, source.id);
    if (!overlap.accepted) {
      source.status = 'error';
      source.message = `重合度 ${overlap.ratioText}，疑似不同源`;
      return;
    }
    await api.updateSource(projectId.value, source.id, sourcePayload(source));
    await api.resolveAuthenticatorToken(projectId.value, {
      account,
      tokenHeader: source.authHeader.trim(),
      sourceId: source.id
    });
    source.status = 'ok';
    source.message = '认证器连接成功';
    sources.value = sortSourcesByWeight(await api.listSources(projectId.value));
    ElMessage.success('认证器连接成功');
  } catch (error) {
    source.status = 'error';
    source.message = errorMessage(error);
  }
}

async function deleteSourceCard(source: SourceDraft) {
  if (!source.id) {
    sourceDrafts.value = sourceDrafts.value.filter((item) => item.localId !== source.localId);
    return;
  }
  source.status = 'saving';
  source.message = '删除中';
  try {
    await api.deleteSource(projectId.value, source.id);
    sourceDrafts.value = sourceDrafts.value.filter((item) => item.localId !== source.localId);
    await reloadWorkbenchAfterSourceChange(true);
    ElMessage.success('来源已删除');
  } catch (error) {
    source.status = 'error';
    source.message = errorMessage(error);
  }
}

async function checkDraftSource(source: SourceDraft) {
  if (!source.url.trim()) {
    ElMessage.warning('请填写 API 文档 URL');
    return;
  }
  source.status = 'checking';
  try {
    const document = await api.inspectSource(projectId.value, {
      name: source.name.trim() || '临时环境',
      url: source.url.trim(),
      authHeader: source.authHeader.trim(),
      weight: source.weight,
      sourceType: source.sourceType,
      cachePolicy: source.cachePolicy,
      ...sourceAuthenticatorPayload(source)
    });
    source.status = 'ok';
    source.message = `${countOperations(document)} 个接口`;
  } catch (error) {
    source.status = 'error';
    source.message = errorMessage(error);
  }
}

async function saveSourceCard(source: SourceDraft) {
  if (!source.name.trim()) {
    ElMessage.warning('请填写环境名称');
    return;
  }
  if (!source.url.trim()) {
    ElMessage.warning('请填写 API 文档 URL');
    return;
  }
  if (!validateSourceAuthenticator(source)) {
    return;
  }
  const previousStatus = source.status;
  const previousMessage = source.message;
  source.status = 'saving';
  source.message = '保存中';
  try {
    const document = await api.inspectSource(projectId.value, {
      name: source.name.trim(),
      url: source.url.trim(),
      authHeader: source.authHeader.trim(),
      weight: source.weight,
      sourceType: source.sourceType,
      cachePolicy: source.cachePolicy,
      ...sourceAuthenticatorPayload(source)
    });
    const overlap = evaluateSourceOverlap(document, source.id);
    if (!overlap.accepted) {
      source.status = 'error';
      source.message = `重合度 ${overlap.ratioText}，疑似不同源`;
      ElMessage.warning(`当前环境与项目重合度仅 ${overlap.ratioText}，不支持接入当前项目`);
      return;
    }
    const payload = sourcePayload(source);
    source.id
      ? await api.updateSource(projectId.value, source.id, payload)
      : await api.createSource(projectId.value, payload);
    await reloadWorkbenchAfterSourceChange(true);
    ElMessage.success('来源已保存');
  } catch (error) {
    source.status = 'error';
    source.message = errorMessage(error);
  } finally {
    if (source.status === 'saving') {
      source.status = previousStatus;
      source.message = previousMessage;
    }
  }
}

async function saveRequestFilters() {
  requestFilters.value = normalizeRequestFilters(requestFilterDraft.value);
  if (!project.value) {
    return;
  }
  project.value = await api.updateProject(projectId.value, {
    name: project.value.name,
    description: project.value.description,
    basePath: project.value.basePath,
    headerFilters: serializeRequestFilters(requestFilters.value)
  });
  localStorage.removeItem(headerFilterStorageKey(projectId.value));
  await loadDocument(true);
  requestFilterDraft.value = requestFilters.value.map((rule) => ({ ...rule }));
  ElMessage.success('请求过滤已保存');
}

async function reloadWorkbenchAfterSourceChange(refreshDocument = false) {
  sources.value = sortSourcesByWeight(await api.listSources(projectId.value));
  sourceDrafts.value = sources.value.map(toSourceDraft);
  if (!enabledSources.value.some((source) => String(source.id) === baseAccessSourceId.value)) {
    workspaceDefaultSourceId.value = String(enabledSources.value[0]?.id ?? '');
  }
  tokenEditingSourceId.value = activeSoftSourceId.value;
  loadTokenProfiles(activeSoftSourceId.value);
  if (refreshDocument) {
    await loadDocument(true);
  }
}

function openTokenDrawer() {
  tokenEditingSourceId.value = activeSoftSourceId.value || String(enabledSources.value[0]?.id ?? '');
  loadTokenProfilesForEditing();
  activeConfigTab.value = 'tokens';
  configDrawerVisible.value = true;
}

function loadTokenProfilesForEditing() {
  loadTokenProfiles(tokenEditingSourceId.value);
}

function loadTokenProfiles(sourceId: string) {
  const currentActiveTokenId = activeTokenId.value;
  tokenProfiles.value = readTokenProfiles(projectId.value, sourceId);
  activeTokenId.value = tokenProfiles.value.find((item) => item.id === currentActiveTokenId)?.id ?? tokenProfiles.value[0]?.id ?? '';
  syncActiveTokenHeaders();
}

function addTokenProfile(mode: TokenProfile['mode'] = 'BOUND') {
  const sourceId = tokenEditingSourceId.value || activeSoftSourceId.value;
  tokenProfiles.value.push({
    id: createUuid(),
    name: tokenProfiles.value.length ? `用户 ${tokenProfiles.value.length + 1}` : '默认用户',
    header: defaultTokenHeader(sourceId),
    token: '',
    mode,
    account: ''
  });
}

function removeTokenProfile(profile: TokenProfile) {
  tokenProfiles.value = tokenProfiles.value.filter((item) => item.id !== profile.id);
  if (activeTokenId.value === profile.id) {
    activeTokenId.value = tokenProfiles.value[0]?.id ?? '';
  }
  persistTokenProfiles();
  if ((tokenEditingSourceId.value || activeSoftSourceId.value) === activeSoftSourceId.value) {
    syncActiveTokenHeaders();
  }
  ElMessage.success('用户对象已删除');
}

function saveTokenProfile(profile: TokenProfile) {
  const targetSourceId = tokenEditingSourceId.value || activeSoftSourceId.value;
  persistTokenProfiles(targetSourceId);
  if (!activeTokenId.value) {
    activeTokenId.value = profile.id;
  }
  if (targetSourceId === activeSoftSourceId.value) {
    syncActiveTokenHeaders();
  }
  ElMessage.success(`已保存用户对象：${profile.name || '未命名用户'}`);
}

function persistTokenProfiles(sourceId = tokenEditingSourceId.value || activeSoftSourceId.value) {
  localStorage.setItem(tokenStorageKey(projectId.value, sourceId), JSON.stringify(tokenProfiles.value));
}

function requestInputName(scope: 'path' | 'header' | 'query', parameterName: string) {
  return `debug-${scope}-${parameterName.replace(/[^a-zA-Z0-9_-]+/g, '-').toLowerCase()}`;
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

function cloneTokenProfiles(sourceId: string) {
  return readTokenProfiles(projectId.value, sourceId).map((profile) => ({
    id: createUuid(),
    name: profile.name,
    header: profile.header,
    token: profile.token,
    mode: profile.mode,
    account: profile.account,
    refreshedAt: profile.refreshedAt
  }));
}

function importTokensFromSource() {
  if (!tokenImportSourceId.value) {
    ElMessage.warning('请选择导入来源');
    return;
  }
  tokenProfiles.value = cloneTokenProfiles(tokenImportSourceId.value);
  activeTokenId.value = tokenProfiles.value[0]?.id ?? '';
  persistTokenProfiles();
  if ((tokenEditingSourceId.value || activeSoftSourceId.value) === activeSoftSourceId.value) {
    syncActiveTokenHeaders();
  }
  ElMessage.success('已导入 Token 用户对象');
}

async function refreshAuthenticatorToken(profile: TokenProfile) {
  const account = profile.account?.trim();
  if (!account) {
    ElMessage.warning('请填写授权账号');
    return;
  }
  const sourceId = Number(tokenEditingSourceId.value || activeSoftSourceId.value);
  profile.status = 'refreshing';
  try {
    const resolved = await api.resolveAuthenticatorToken(projectId.value, {
      account,
      tokenHeader: profile.header || defaultTokenHeader(String(sourceId)),
      sourceId: Number.isFinite(sourceId) ? sourceId : undefined
    });
    profile.token = resolved.token;
    profile.header = resolved.tokenHeader || profile.header;
    profile.name = profile.name || resolved.name || account;
    profile.refreshedAt = resolved.refreshedAt;
    persistTokenProfiles();
    if ((tokenEditingSourceId.value || activeSoftSourceId.value) === activeSoftSourceId.value) {
      syncActiveTokenHeaders();
    }
    ElMessage.success('认证器 Token 已刷新');
  } catch (error) {
    ElMessage.error(errorMessage(error));
  } finally {
    profile.status = undefined;
  }
}

function tokenModeLabel(mode: TokenProfile['mode']) {
  return mode === 'AUTHENTICATOR' ? '认证器模式' : '绑定模式';
}

function tokenProfileMeta(profile: TokenProfile) {
  if (profile.mode === 'AUTHENTICATOR') {
    return profile.refreshedAt ? `认证器获取 · ${profile.refreshedAt}` : '通过授权账号从认证器获取 Token。';
  }
  return '手动绑定 Token，按环境保存在当前浏览器。';
}

function openJsonDrawer() {
  jsonDrawerVisible.value = true;
}

function apiOrigin() {
  return `http://127.0.0.1:${runtimeListenPort.value}`;
}

function absoluteApiUrl(path: string) {
  return `${apiOrigin()}${path}`;
}

function swagger2JsonRoute(sourceId: number) {
  const prefix = project.value?.proxyPrefix || `project-${projectId.value}`;
  void sourceId;
  return `/${prefix}/swagger-source/v2`;
}

function swagger3JsonRoute(sourceId: number) {
  const prefix = project.value?.proxyPrefix || `project-${projectId.value}`;
  void sourceId;
  return `/${prefix}/swagger-source/v3`;
}

function swagger2JsonUrl(sourceId: number) {
  return absoluteApiUrl(swagger2JsonRoute(sourceId));
}

function swagger3JsonUrl(sourceId: number) {
  return absoluteApiUrl(swagger3JsonRoute(sourceId));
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
    authenticatorType: source.authenticatorType === 'SSO_TWO_STEP' ? 'SSO_TWO_STEP' : 'NONE',
    ssoSessionUrl: source.ssoSessionUrl ?? '',
    ssoTokenUrl: source.ssoTokenUrl ?? '',
    ssoAppId: source.ssoAppId ?? '',
    ssoSessionAccountField: source.ssoSessionAccountField ?? '',
    ssoSessionAppIdField: source.ssoSessionAppIdField ?? '',
    ssoSessionCodeJsonPath: source.ssoSessionCodeJsonPath ?? '',
    ssoTokenSessionCodeField: source.ssoTokenSessionCodeField ?? '',
    ssoTokenAppIdField: source.ssoTokenAppIdField ?? '',
    ssoTokenJsonPath: source.ssoTokenJsonPath ?? '',
    authenticatorAccount: '',
    authenticatorAdvancedOpen: false,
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

function heartbeatStatusClass(source?: SwaggerSource) {
  if (source?.lastHeartbeatStatus === 'SUCCESS') {
    return 'is-online';
  }
  if (source?.lastHeartbeatStatus === 'FAILED') {
    return 'is-offline';
  }
  return 'is-unknown';
}

function heartbeatStatusTitle(source?: SwaggerSource) {
  if (!source) {
    return '未检测';
  }
  if (source.lastHeartbeatStatus === 'SUCCESS') {
    return source.lastHeartbeatAt ? `在线 · ${formatDateTime(source.lastHeartbeatAt)}` : '在线';
  }
  if (source.lastHeartbeatStatus === 'FAILED') {
    return source.lastHeartbeatAt ? `离线 · ${formatDateTime(source.lastHeartbeatAt)}` : '离线';
  }
  return '未检测';
}

function readTokenProfiles(projectIdValue: number, sourceId: string): TokenProfile[] {
  const raw = localStorage.getItem(tokenStorageKey(projectIdValue, sourceId));
  if (!raw) {
    return [defaultTokenProfile(sourceId)];
  }
  try {
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) {
      return [];
    }
    const profiles = parsed
      .filter((profile) => profile && typeof profile === 'object')
      .map((profile, index) => normalizeStoredTokenProfile(profile as Partial<TokenProfile>, sourceId, index));
    return profiles.length ? profiles : [];
  } catch {
    return [];
  }
}

function defaultTokenProfile(sourceId: string): TokenProfile {
  return {
    id: createUuid(),
    name: '默认用户',
    header: defaultTokenHeader(sourceId),
    token: '',
    mode: 'BOUND'
  };
}

function normalizeStoredTokenProfile(profile: Partial<TokenProfile>, sourceId: string, index: number): TokenProfile {
  const mode = profile.mode === 'AUTHENTICATOR' ? 'AUTHENTICATOR' : 'BOUND';
  return {
    id: typeof profile.id === 'string' && profile.id ? profile.id : `token-${index}`,
    name: typeof profile.name === 'string' ? profile.name : `用户 ${index + 1}`,
    header: typeof profile.header === 'string' ? profile.header : defaultTokenHeader(sourceId),
    token: typeof profile.token === 'string' ? profile.token : '',
    mode,
    account: typeof profile.account === 'string' ? profile.account : '',
    refreshedAt: typeof profile.refreshedAt === 'string' ? profile.refreshedAt : undefined
  };
}

function defaultTokenHeader(sourceId: string) {
  const source = sources.value.find((item) => String(item.id) === sourceId) ?? activeAccessSource.value;
  return source?.authHeader?.trim() || 'Authorization';
}

function buildInitialHeaders(operation: ApiOperation) {
  const headers: Record<string, string> = {};
  for (const parameter of mergeHeaderParameters(operation.headerParameters, activeToken.value?.header)) {
    headers[parameter.name] = '';
  }
  return applyCurrentTokenToHeaders(headers);
}

function mergeHeaderParameters(parameters: ApiParameter[], tokenHeader?: string) {
  const merged: ApiParameter[] = [];
  const seen = new Set<string>();
  for (const parameter of parameters) {
    const normalized = normalizeHeaderName(parameter.name);
    if (!normalized || seen.has(normalized)) {
      continue;
    }
    seen.add(normalized);
    merged.push(parameter);
  }
  const resolvedTokenHeader = resolveActiveTokenHeaderName(tokenHeader);
  const normalizedTokenHeader = normalizeHeaderName(resolvedTokenHeader);
  if (normalizedTokenHeader && !seen.has(normalizedTokenHeader)) {
    merged.push({
      name: resolvedTokenHeader,
      in: 'header',
      required: false,
      description: '',
      schemaType: 'string'
    });
  }
  return filterHeaderParameters(merged);
}

function normalizeHeaderName(name: string) {
  return name.trim().toLowerCase();
}

function resolveActiveTokenHeaderName(header = activeToken.value?.header) {
  return header?.trim() || defaultTokenHeader(activeSoftSourceId.value);
}

function normalizePathForAggregate(path: string) {
  return path.replace(/\{[^}]+\}/g, '{}');
}

function uniqueStrings(values: string[]) {
  return Array.from(new Set(values.filter(Boolean)));
}

function findOperationVariant(aggregateKey: string, sourceId: string) {
  return (sourceOperations.value[sourceId] ?? []).find((operation) => operation.aggregateKey === aggregateKey) ?? null;
}

function resolveDisplayedOperation(operation: ApiOperation | null) {
  if (!operation) {
    return null;
  }
  const tab = openTabs.value.find((item) => item.aggregateKey === operation.aggregateKey);
  if (!tab) {
    return operation;
  }
  return findOperationVariant(operation.aggregateKey, tab.documentSourceId) ?? operation;
}

function syncTabSourceSelection() {
  if (!activeTab.value) {
    return;
  }
}

function compareOperationCompatibility(current: ApiOperation, target: ApiOperation): OperationCompatibility {
  const missingPathParameters = diffParameterNames(current.pathParameters, target.pathParameters);
  const missingQueryParameters = diffParameterNames(current.queryParameters, target.queryParameters);
  const missingHeaderParameters = diffParameterNames(current.headerParameters, target.headerParameters);
  const missingBody = Boolean(current.requestBodySchema && !target.requestBodySchema);
  return {
    matches: !missingPathParameters.length && !missingQueryParameters.length && !missingHeaderParameters.length && !missingBody,
    missingPathParameters,
    missingQueryParameters,
    missingHeaderParameters,
    missingBody
  };
}

function diffParameterNames(current: ApiParameter[], target: ApiParameter[]) {
  const targetNames = new Set(target.map((parameter) => parameter.name));
  return current.map((parameter) => parameter.name).filter((name) => !targetNames.has(name));
}

function buildCompatibilityMessage(compatibility: OperationCompatibility) {
  const issues: string[] = [];
  if (compatibility.missingPathParameters.length) {
    issues.push(`Path 缺少 ${compatibility.missingPathParameters.join('、')}`);
  }
  if (compatibility.missingQueryParameters.length) {
    issues.push(`Query 缺少 ${compatibility.missingQueryParameters.join('、')}`);
  }
  if (compatibility.missingHeaderParameters.length) {
    issues.push(`Header 缺少 ${compatibility.missingHeaderParameters.join('、')}`);
  }
  if (compatibility.missingBody) {
    issues.push('Body 结构不兼容');
  }
  return issues.length ? issues.join('\n') : '参数兼容';
}

function applySoftSourceSwitch(target: ApiOperation, nextSourceId: string) {
  const tab = activeTab.value;
  const operation = activeOperation.value;
  if (!tab || !operation) {
    tokenEditingSourceId.value = nextSourceId;
    loadTokenProfiles(nextSourceId);
    return;
  }
  const currentForm = requestForm(operation);
  const nextForm = mapRequestFormForOperation(currentForm, target);
  requestForms.value = { ...requestForms.value, [target.key]: nextForm };
  tab.documentSourceId = target.sourceId;
  tab.softSourceId = nextSourceId;
  tab.key = target.key;
  tab.method = target.method;
  tab.title = operationTitle(target);
  activeOperationKey.value = target.key;
  tokenEditingSourceId.value = nextSourceId;
  loadTokenProfiles(nextSourceId);
}

function mapRequestFormForOperation(currentForm: RequestForm, target: ApiOperation): RequestForm {
  return {
    path: Object.fromEntries(target.pathParameters.map((parameter) => [parameter.name, currentForm.path[parameter.name] ?? ''])),
    query: Object.fromEntries(target.queryParameters.map((parameter) => [parameter.name, currentForm.query[parameter.name] ?? ''])),
    headers: Object.fromEntries(mergeHeaderParameters(target.headerParameters, activeToken.value?.header).map((parameter) => [parameter.name, currentForm.headers[parameter.name] ?? ''])),
    body: currentForm.body
  };
}

function resolveRoutePrefixForOperation(_operation: ApiOperation | null, _source?: SwaggerSource) {
  return normalizeRoutePrefix(project.value?.basePath || '');
}

function normalizeRoutePrefix(value: string) {
  const trimmed = value.trim();
  if (!trimmed || trimmed === '/') {
    return '';
  }
  const prefixed = trimmed.startsWith('/') ? trimmed : `/${trimmed}`;
  return prefixed.replace(/\/+$/, '');
}

function evaluateSourceOverlap(document: Record<string, unknown>, sourceId?: number) {
  const candidateKeys = new Set(readOperations(document, {
    id: sourceId ?? -1,
    projectId: projectId.value,
    name: '候选环境',
    url: '',
    enabled: true,
    authHeader: '',
    weight: 0
  } as SwaggerSource).map((operation) => operation.aggregateKey));
  const reference = chooseReferenceSource(sourceId);
  if (!reference) {
    return { accepted: true, ratio: 1, ratioText: '100%' };
  }
  const referenceKeys = new Set((sourceOperations.value[String(reference.id)] ?? []).map((operation) => operation.aggregateKey));
  const intersection = Array.from(candidateKeys).filter((key) => referenceKeys.has(key)).length;
  const base = Math.max(candidateKeys.size, referenceKeys.size, 1);
  const ratio = intersection / base;
  return { accepted: ratio >= 0.8, ratio, ratioText: `${Math.round(ratio * 100)}%` };
}

function chooseReferenceSource(sourceId?: number) {
  const candidates = enabledSources.value.filter((source) => source.id !== sourceId);
  return [...candidates].sort((a, b) => (b.weight ?? 0) - (a.weight ?? 0) || a.id - b.id)[0];
}

function findHeaderKey(headers: Record<string, string>, headerName: string) {
  const normalizedTarget = normalizeHeaderName(headerName);
  return Object.keys(headers).find((key) => normalizeHeaderName(key) === normalizedTarget);
}

function applyCurrentTokenToHeaders(headers: Record<string, string>) {
  const nextHeaders = { ...headers };
  const tokenHeader = resolveActiveTokenHeaderName();
  const preferredKey = findHeaderKey(nextHeaders, tokenHeader) ?? tokenHeader;
  const trackedHeaders = new Set(
    tokenProfiles.value
      .map((profile) => normalizeHeaderName(profile.header || defaultTokenHeader(activeSoftSourceId.value)))
      .filter(Boolean)
  );
  for (const key of Object.keys(nextHeaders)) {
    if (trackedHeaders.has(normalizeHeaderName(key))) {
      delete nextHeaders[key];
    }
  }
  const filteredNames = new Set(requestFilters.value.filter((filter) => filter.enabled).map(filterHeaderName).filter(Boolean).map((name) => name.toLowerCase()));
  if (filteredNames.has(normalizeHeaderName(preferredKey))) {
    return nextHeaders;
  }
  nextHeaders[preferredKey] = activeToken.value?.token ?? '';
  return nextHeaders;
}

function syncActiveTokenHeaders() {
  const nextForms = Object.fromEntries(
    Object.entries(requestForms.value).map(([key, form]) => [
      key,
      {
        ...form,
        headers: applyCurrentTokenToHeaders(form.headers)
      }
    ])
  );
  requestForms.value = nextForms;
}

function normalizeOutgoingHeaders(headers: Record<string, string>) {
  const merged = new Map<string, { key: string; value: string }>();
  const filteredNames = new Set(requestFilters.value.filter((filter) => filter.enabled).map(filterHeaderName).filter(Boolean).map((name) => name.toLowerCase()));
  for (const [key, value] of Object.entries(headers)) {
    const trimmedKey = key.trim();
    if (!trimmedKey) {
      continue;
    }
    const normalizedKey = normalizeHeaderName(trimmedKey);
    if (filteredNames.has(normalizedKey)) {
      continue;
    }
    const existing = merged.get(normalizedKey);
    if (!existing || (!existing.value && value)) {
      merged.set(normalizedKey, { key: existing?.key ?? trimmedKey, value });
    }
  }
  return Object.fromEntries(
    Array.from(merged.values())
      .filter((entry) => entry.value !== '')
      .map((entry) => [entry.key, entry.value])
  );
}

function filterRequestBodyText(body: string) {
  if (!body.trim()) {
    return body;
  }
  try {
    const parsed = JSON.parse(body);
    const filtered = filterBodyValue(parsed, requestFilters.value);
    return JSON.stringify(filtered, null, 2);
  } catch {
    return body;
  }
}

function applyRequestFiltersToForms() {
  const filteredNames = new Set(requestFilters.value.filter((filter) => filter.enabled).map(filterHeaderName).filter(Boolean).map((name) => name.toLowerCase()));
  const nextForms = { ...requestForms.value };
  for (const form of Object.values(nextForms)) {
    form.headers = Object.fromEntries(Object.entries(form.headers).filter(([key]) => !filteredNames.has(normalizeHeaderName(key))));
    if (form.body.trim()) {
      try {
        form.body = JSON.stringify(filterBodyValue(JSON.parse(form.body), requestFilters.value), null, 2);
      } catch {
        // Preserve an invalid draft so the editor can report the syntax error.
      }
    }
  }
  requestForms.value = nextForms;
}

function tokenStorageKey(projectIdValue: number, sourceId: string) {
  return `swagger-translation:tokens:${projectIdValue}:${sourceId || 'default'}`;
}

function readRequestFilters(): RequestFilter[] {
  if (project.value?.headerFilters != null) {
    return parseRequestFilters(project.value.headerFilters);
  }
  const legacyFilters = parseRequestFilters(localStorage.getItem(headerFilterStorageKey(projectId.value)));
  if (legacyFilters.length) {
    return legacyFilters;
  }
  return [];
}

function headerFilterStorageKey(projectIdValue: number) {
  return `swagger-translation:header-filters:${projectIdValue}`;
}

function filterHeaderParameters(parameters: ApiParameter[]) {
  const filters = requestFilters.value
    .filter((filter) => filter.enabled)
    .map(filterHeaderName)
    .filter(Boolean)
    .map((name) => name.toLowerCase());
  return parameters.filter((parameter) => parameter.in !== 'header' || !filters.includes(parameter.name.toLowerCase()));
}

function previewRequestFilter(filter: RequestFilter) {
  const operation = activeOperation.value;
  if (!operation) {
    return '打开接口后显示命中情况';
  }
  const headerName = filterHeaderName(filter);
  if (headerName) {
    const hit = operation.parameters.some((parameter) => parameter.in === 'header' && parameter.name.toLowerCase() === headerName.toLowerCase());
    return hit ? `当前接口命中 Header：${headerName}` : `当前接口未找到 Header：${headerName}`;
  }
  if (!hasFilterTarget(operation.requestBodyExample, filter)) {
    return '当前示例未找到该 Body 路径';
  }
  const preview = JSON.stringify(readFilterTarget(operation.requestBodyExample, filter));
  return `命中 ${preview && preview.length > 70 ? `${preview.slice(0, 67)}...` : preview}`;
}

function readParameters(value: unknown): ApiParameter[] {
  return asArray(value)
    .map((item) => asRecord(item))
    .filter((item): item is Record<string, unknown> => Boolean(item))
    .map((item) => ({
      name: textValue(item.name),
      in: textValue(item.in),
      required: item.required === true,
      description: textValue(item.description),
      schemaType: schemaType(item.schema)
    }));
}

function readRequestBodyTypes(value: unknown): string[] {
  const requestBody = asRecord(value);
  const content = asRecord(requestBody?.content);
  return content ? Object.keys(content) : [];
}

function readResponses(value: unknown, document: Record<string, unknown> | null): ApiResponse[] {
  const responses = asRecord(value);
  if (!responses) {
    return [];
  }
  return Object.entries(responses)
    .map(([code, responseValue]) => {
      const response = resolveResponse(responseValue, document);
      const content = asRecord(response?.content);
      const schema = firstContentSchema(content);
      const headers = readResponseHeaders(response?.headers);
      return {
        code,
        description: textValue(response?.description),
        mediaTypes: content ? Object.keys(content) : [],
        headers,
        schema: schemaModel(schema, 'body', document),
        example: readContentExample(content, document),
        hasContent: Boolean(content && Object.keys(content).length),
        hasHeaders: headers.length > 0
      };
    })
    .filter((response) => response.hasContent || response.hasHeaders || !isBoilerplateResponse(response.code, response.description))
    .map(({ hasHeaders: _hasHeaders, ...response }) => response);
}

function readResponseHeaders(value: unknown): ApiParameter[] {
  const headers = asRecord(value);
  if (!headers) {
    return [];
  }
  return Object.entries(headers).map(([name, headerValue]) => {
    const header = asRecord(headerValue);
    return {
      name,
      in: 'header',
      required: false,
      description: textValue(header?.description),
      schemaType: schemaType(header?.schema)
    };
  });
}

function resolveResponse(value: unknown, document: Record<string, unknown> | null): Record<string, unknown> | null {
  const response = asRecord(value);
  const ref = textValue(response?.$ref);
  const prefix = '#/components/responses/';
  if (!response || !ref.startsWith(prefix)) {
    return response;
  }
  const responseName = decodeURIComponent(ref.slice(prefix.length));
  const resolved = asRecord(asRecord(document?.components)?.responses)?.[responseName];
  const resolvedResponse = asRecord(resolved);
  return resolvedResponse ? { ...resolvedResponse, description: response.description ?? resolvedResponse.description } : response;
}

function isBoilerplateResponse(code: string, description: string) {
  const normalized = description.trim().toLowerCase();
  const boilerplate = new Set([
    '',
    'ok',
    'created',
    'accepted',
    'no content',
    'bad request',
    'unauthorized',
    'forbidden',
    'not found',
    'method not allowed',
    'conflict',
    'internal server error',
    'default response'
  ]);
  return code === 'default' || boilerplate.has(normalized);
}

function readRequestBodySchema(value: unknown, document: Record<string, unknown> | null): SchemaNode | null {
  const requestBody = asRecord(value);
  const content = asRecord(requestBody?.content);
  const schema = firstContentSchema(content);
  return schemaModel(schema, 'body', document);
}

function readRequestBodyExample(value: unknown, document: Record<string, unknown> | null): unknown {
  const requestBody = asRecord(value);
  const content = asRecord(requestBody?.content);
  return readContentExample(content, document);
}

function firstContentSchema(content: Record<string, unknown> | null): unknown {
  return preferredContent(content)?.schema ?? null;
}

function preferredContent(content: Record<string, unknown> | null): Record<string, unknown> | null {
  if (!content) {
    return null;
  }
  return asRecord(content['application/json']) ?? asRecord(content['*/*']) ?? asRecord(Object.values(content)[0]);
}

function readContentExample(content: Record<string, unknown> | null, document: Record<string, unknown> | null): unknown {
  const mediaType = preferredContent(content);
  if (!mediaType) {
    return null;
  }
  if (mediaType.example !== undefined) {
    return mediaType.example;
  }
  const examples = asRecord(mediaType.examples);
  const firstExample = examples ? Object.values(examples)[0] : undefined;
  const exampleObject = asRecord(firstExample);
  if (exampleObject?.value !== undefined) {
    return exampleObject.value;
  }
  return schemaExample(mediaType.schema, new Set(), 0, document);
}

function schemaModel(value: unknown, fallbackName: string, document: Record<string, unknown> | null): SchemaNode | null {
  const schema = resolveSchema(value, new Set(), document);
  if (!schema) {
    return null;
  }
  return buildSchemaNode(value, schemaDisplayName(value, schema, fallbackName), false, 'root', new Set(), 0, document, fallbackName);
}

function buildSchemaNode(
  value: unknown,
  name: string,
  required: boolean,
  kind: 'root' | 'field',
  seenRefs: Set<string>,
  depth: number,
  document: Record<string, unknown> | null,
  path = name
): SchemaNode | null {
  if (depth > 6) {
    return null;
  }
  const rawSchema = asRecord(value);
  const schema = resolveSchema(value, seenRefs, document);
  if (!schema) {
    return null;
  }
  const node: SchemaNode = {
    id: `${kind}:${path}:${depth}:${schemaType(rawSchema ?? schema)}`,
    name,
    path,
    type: schemaType(rawSchema ?? schema),
    description: textValue(rawSchema?.description) || textValue(schema.description),
    required,
    kind
  };
  const childSchema = schema.type === 'array' ? resolveSchema(schema.items, new Set(seenRefs), document) : schema;
  const fields = collectSchemaFields(childSchema, new Set(seenRefs), document);
  if (!fields.properties) {
    const additionalProperties = asRecord(childSchema?.additionalProperties);
    if (additionalProperties) {
      const mapChild = buildSchemaNode(
        additionalProperties,
        '<key>',
        false,
        'field',
        new Set(seenRefs),
        depth + 1,
        document,
        `${path}.<key>`
      );
      if (mapChild) {
        node.children = [mapChild];
      }
    }
    return node;
  }
  const children = Object.entries(fields.properties)
    .map(([propertyName, propertyValue]) => buildSchemaNode(
      propertyValue,
      propertyName,
      fields.required.has(propertyName),
      'field',
      new Set(seenRefs),
      depth + 1,
      document,
      `${path}.${propertyName}`
    ))
    .filter((item): item is SchemaNode => Boolean(item));
  if (children.length) {
    node.children = children;
  }
  return node;
}

function collectSchemaFields(
  schema: Record<string, unknown> | null | undefined,
  seenRefs: Set<string>,
  document: Record<string, unknown> | null
): { properties: Record<string, unknown> | null; required: Set<string> } {
  if (!schema) {
    return { properties: null, required: new Set() };
  }
  const properties: Record<string, unknown> = {};
  const required = new Set(asArray(schema.required).map((item) => String(item)));
  const directProperties = asRecord(schema.properties);
  if (directProperties) {
    Object.assign(properties, directProperties);
  }
  for (const item of asArray(schema.allOf)) {
    const resolved = resolveSchema(item, new Set(seenRefs), document);
    const nested = collectSchemaFields(resolved, new Set(seenRefs), document);
    if (nested.properties) {
      Object.assign(properties, nested.properties);
    }
    nested.required.forEach((field) => required.add(field));
  }
  return Object.keys(properties).length ? { properties, required } : { properties: null, required };
}

function resolveSchema(value: unknown, seenRefs: Set<string>, document: Record<string, unknown> | null): Record<string, unknown> | null {
  const schema = asRecord(value);
  if (!schema) {
    return null;
  }
  const ref = textValue(schema.$ref);
  if (!ref) {
    return schema;
  }
  if (seenRefs.has(ref)) {
    return schema;
  }
  seenRefs.add(ref);
  const resolved = resolveRef(ref, document);
  return resolved ? { ...resolved, description: schema.description ?? resolved.description } : schema;
}

function resolveRef(ref: string, document: Record<string, unknown> | null): Record<string, unknown> | null {
  const prefix = '#/components/schemas/';
  if (!ref.startsWith(prefix)) {
    return null;
  }
  const schemaName = decodeURIComponent(ref.slice(prefix.length));
  return asRecord(asRecord(document?.components)?.schemas)?.[schemaName] as Record<string, unknown> | null;
}

function schemaExample(
  value: unknown,
  seenRefs: Set<string>,
  depth: number,
  document: Record<string, unknown> | null
): Record<string, unknown> | unknown[] | string | number | boolean | null {
  if (depth > 4) {
    return null;
  }
  const schema = resolveSchema(value, seenRefs, document);
  if (!schema) {
    return null;
  }
  if (schema.example !== undefined) {
    return schema.example as Record<string, unknown> | unknown[] | string | number | boolean | null;
  }
  if (schema.default !== undefined) {
    return schema.default as Record<string, unknown> | unknown[] | string | number | boolean | null;
  }
  if (schema.type === 'array') {
    const item = schemaExample(schema.items, new Set(seenRefs), depth + 1, document);
    return item === null ? [] : [item];
  }
  const fields = collectSchemaFields(schema, new Set(seenRefs), document);
  if (fields.properties) {
    const result: Record<string, unknown> = {};
    for (const [name, property] of Object.entries(fields.properties)) {
      result[name] = schemaExample(property, new Set(seenRefs), depth + 1, document);
    }
    return result;
  }
  const additionalProperties = asRecord(schema.additionalProperties);
  if (additionalProperties) {
    return { key: schemaExample(additionalProperties, new Set(seenRefs), depth + 1, document) };
  }
  switch (schema.type) {
    case 'integer':
    case 'number':
      return 0;
    case 'boolean':
      return false;
    case 'string':
      return '';
    default:
      return null;
  }
}

function schemaType(value: unknown): string {
  const schema = asRecord(value);
  if (!schema) {
    return '-';
  }
  const refName = refSchemaName(textValue(schema.$ref));
  if (schema.type === 'array') {
    return `array[${schemaType(schema.items)}]`;
  }
  if (schema.type === 'integer' && schema.format) {
    return `integer(${textValue(schema.format)})`;
  }
  if (schema.type === 'number' && schema.format) {
    return `number(${textValue(schema.format)})`;
  }
  return textValue(schema.type) || textValue(schema.format) || refName || textValue(schema.title) || '-';
}

function schemaDisplayName(value: unknown, schema: Record<string, unknown>, fallbackName: string) {
  const raw = asRecord(value);
  return refSchemaName(textValue(raw?.$ref)) || textValue(raw?.title) || textValue(schema.title) || fallbackName;
}

function refSchemaName(ref: string) {
  return ref ? decodeURIComponent(ref.split('/').pop() || '') : '';
}

function operationTitle(operation: ApiOperation) {
  return operation.summary || operation.operationId || operation.path;
}

function formatResponseText(text: string) {
  if (!text) {
    return '';
  }
  try {
    return JSON.stringify(JSON.parse(text), null, 2);
  } catch {
    return text;
  }
}

function responseCodeTone(code: string) {
  const value = Number(code);
  if (value >= 500) return 'error';
  if (value >= 400) return 'warning';
  if (value >= 300) return 'redirect';
  if (value >= 200 && value < 300) return 'success';
  return 'neutral';
}

function countOperations(document: Record<string, unknown>) {
  const paths = asRecord(document.paths);
  if (!paths) {
    return 0;
  }
  const methods = new Set(httpMethods);
  return Object.values(paths).reduce<number>((total, pathItem) => {
    const item = asRecord(pathItem);
    return total + (item ? Object.keys(item).filter((key) => methods.has(key)).length : 0);
  }, 0);
}

function normalizeSearch(value: string) {
  return value.trim().toLowerCase();
}

function compactSearchToken(value: string) {
  return normalizeSearch(value).replace(/[^a-z0-9\u4e00-\u9fa5]+/gi, '');
}

function matchesSearchKeyword(value: string, keyword: string, compactKeyword: string) {
  const normalizedValue = normalizeSearch(value);
  if (normalizedValue.includes(keyword)) {
    return true;
  }
  if (!compactKeyword) {
    return false;
  }
  return compactSearchToken(normalizedValue).includes(compactKeyword);
}

function asRecord(value: unknown): Record<string, unknown> | null {
  return value && typeof value === 'object' && !Array.isArray(value) ? value as Record<string, unknown> : null;
}

function asArray(value: unknown): unknown[] {
  return Array.isArray(value) ? value : [];
}

function textValue(value: unknown): string {
  return typeof value === 'string' ? value : '';
}

function errorMessage(error: unknown): string {
  const responseMessage = asRecord(asRecord(error)?.response)?.data;
  const apiMessage = asRecord(responseMessage)?.message;
  if (typeof apiMessage === 'string' && apiMessage.trim()) {
    return apiMessage;
  }
  const message = asRecord(error)?.message;
  return typeof message === 'string' && message.trim() ? message : '请求失败';
}

onMounted(async () => {
  document.addEventListener('pointerdown', handleJsonExampleOutsidePointer);
  document.addEventListener('pointerdown', handleTabContextMenuPointerDown, true);
  document.addEventListener('keydown', handleTabContextMenuKeydown, true);
  document.addEventListener('scroll', handleTabContextMenuViewportChange, true);
  window.addEventListener('resize', closeTabContextMenu);
  window.addEventListener('workbench-window-action', handleWindowAction);
  window.addEventListener('workbench-source-change', handleWindowSourceChange);
  window.addEventListener('workbench-sources-change', handleSourcesChange);
  window.addEventListener('workbench-token-change', handleWindowTokenChange);
  window.addEventListener('workbench-request-filters-change', handleRequestFiltersChange);
  window.addEventListener('workbench-detail-mode-change', handleDetailModeChange);
  if (isDetachedOperation.value) {
    defaultDetailMode.value = 'docs';
  }
  window.dispatchEvent(new CustomEvent('workbench-detail-mode-state', { detail: workspaceDetailMode.value }));
  await loadAll();
  await loadDocument();
  openDetachedOperationFromQuery();
  openTabsResizeObserver = typeof ResizeObserver !== 'undefined'
    ? new ResizeObserver(updateOpenTabsScrollMetrics)
    : null;
  if (openTabsResizeObserver && openTabsViewportRef.value) openTabsResizeObserver.observe(openTabsViewportRef.value);
  await nextTick(updateOpenTabsScrollMetrics);
  window.addEventListener('pointermove', handleSidebarResize);
  window.addEventListener('pointerup', stopSidebarResize);
});

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', handleJsonExampleOutsidePointer);
  document.removeEventListener('pointerdown', handleTabContextMenuPointerDown, true);
  document.removeEventListener('keydown', handleTabContextMenuKeydown, true);
  document.removeEventListener('scroll', handleTabContextMenuViewportChange, true);
  window.removeEventListener('resize', closeTabContextMenu);
  window.removeEventListener('workbench-window-action', handleWindowAction);
  window.removeEventListener('workbench-source-change', handleWindowSourceChange);
  window.removeEventListener('workbench-sources-change', handleSourcesChange);
  window.removeEventListener('workbench-token-change', handleWindowTokenChange);
  window.removeEventListener('workbench-request-filters-change', handleRequestFiltersChange);
  window.removeEventListener('workbench-detail-mode-change', handleDetailModeChange);
  if (workbenchCacheWriteTimer !== null) {
    window.clearTimeout(workbenchCacheWriteTimer);
    workbenchCacheWriteTimer = null;
  }
  persistWorkbenchCache();
  for (const [element, timer] of scrollbarHideTimers) {
    window.clearTimeout(timer);
    element.classList.remove('is-scrolling');
  }
  scrollbarHideTimers.clear();
  openTabsResizeObserver?.disconnect();
  openTabsResizeObserver = null;
  stopOpenTabsScrollbarDrag();
  if (openTabsScrollHideTimer !== null) {
    window.clearTimeout(openTabsScrollHideTimer);
    openTabsScrollHideTimer = null;
  }
  window.removeEventListener('pointermove', handleSidebarResize);
  window.removeEventListener('pointerup', stopSidebarResize);
});

function showScrollbarTemporarily(event: Event) {
  const element = event.target;
  if (!(element instanceof HTMLElement)) return;

  element.classList.add('is-scrolling');
  const existingTimer = scrollbarHideTimers.get(element);
  if (existingTimer !== undefined) window.clearTimeout(existingTimer);

  const timer = window.setTimeout(() => {
    element.classList.remove('is-scrolling');
    scrollbarHideTimers.delete(element);
  }, 1100);
  scrollbarHideTimers.set(element, timer);
}

function readSidebarWidth() {
  const value = Number(localStorage.getItem('swagger-translation:sidebar-width'));
  return Number.isFinite(value) ? Math.min(480, Math.max(240, value)) : 280;
}

function startSidebarResize(event: PointerEvent) {
  if (event.button !== 0) return;
  sidebarResizing.value = true;
  document.body.classList.add('is-resizing-sidebar');
  document.body.classList.add('is-sidebar-resizing');
  (event.currentTarget as HTMLElement).setPointerCapture?.(event.pointerId);
}

function handleSidebarResize(event: PointerEvent) {
  if (!sidebarResizing.value) return;
  sidebarWidth.value = Math.min(480, Math.max(240, event.clientX));
}

function stopSidebarResize() {
  if (!sidebarResizing.value) return;
  sidebarResizing.value = false;
  document.body.classList.remove('is-resizing-sidebar');
  document.body.classList.remove('is-sidebar-resizing');
  localStorage.setItem('swagger-translation:sidebar-width', String(sidebarWidth.value));
}

function collapseAllGroups() {
  collapsedGroups.value = new Set(operationGroups.value.map((group) => group.name));
}

function expandAllGroups() {
  collapsedGroups.value = new Set();
}

function toggleAllGroups() {
  if (allGroupsCollapsed.value) {
    expandAllGroups();
  } else {
    collapseAllGroups();
  }
}

watch(defaultDetailMode, (mode) => {
  sessionStorage.setItem(detailModeStorageKey, mode);
});

watch(workspaceDetailMode, (mode) => {
  window.dispatchEvent(new CustomEvent('workbench-detail-mode-state', { detail: mode }));
});

watch(
  [defaultDetailMode, workspaceDefaultSourceId, activeOperationKey, openTabs, operationSearchKeyword, collapsedGroups, requestForms],
  schedulePersistWorkbenchCache,
  { deep: true }
);

function readStoredDetailMode(): 'docs' | 'debug' {
  const stored = sessionStorage.getItem(detailModeStorageKey);
  return stored === 'debug' ? 'debug' : 'docs';
}

function handleDetailModeChange(event: Event) {
  const mode = (event as CustomEvent<'docs' | 'debug'>).detail;
  if (mode === 'docs' || mode === 'debug') {
    workspaceDetailMode.value = mode;
  }
}
</script>

<style scoped>
.base-environment-control {
  position: relative;
  display: flex;
  align-items: center;
  gap: 8px;
}

.environment-option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.environment-option-label {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.environment-option-indicator {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  flex: 0 0 16px;
}

.environment-status-dot {
  width: 8px;
  height: 8px;
  flex: 0 0 8px;
  border-radius: 999px;
  background: #c7cfdb;
}

.environment-status-dot.is-online {
  background: #22c55e;
  box-shadow: 0 0 0 3px rgba(34, 197, 94, 0.14);
}

.environment-status-dot.is-offline {
  background: #ef4444;
  box-shadow: 0 0 0 3px rgba(239, 68, 68, 0.12);
}

.environment-status-current {
  position: absolute;
  top: 50%;
  right: 34px;
  transform: translateY(-50%);
  pointer-events: none;
}

.environment-status-spinner {
  color: #7c5cff;
  animation: environment-spin 0.9s linear infinite;
}

@keyframes environment-spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

.base-environment-hint {
  color: #7a859f;
  font-size: 12px;
  line-height: 1;
  white-space: nowrap;
}

.topbar-select-icon {
  color: #7a859f;
}

.endpoint-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
}

</style>
