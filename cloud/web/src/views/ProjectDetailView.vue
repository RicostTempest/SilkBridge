<template>
  <div class="api-console">
    <aside class="api-tree-sidebar">
      <div class="tree-project-head">
        <el-button class="project-back-button" circle @click="router.push('/projects')">
          <ArrowLeft :size="15" />
        </el-button>
        <div class="sidebar-mode-switch" role="tablist" aria-label="默认查看模式">
          <button
            type="button"
            class="sidebar-mode-option"
            :class="{ active: defaultDetailMode === 'docs' }"
            :aria-pressed="defaultDetailMode === 'docs'"
            @click="defaultDetailMode = 'docs'"
          >
            文档
          </button>
          <button
            type="button"
            class="sidebar-mode-option"
            :class="{ active: defaultDetailMode === 'debug' }"
            :aria-pressed="defaultDetailMode === 'debug'"
            @click="defaultDetailMode = 'debug'"
          >
            调试
          </button>
        </div>
        <el-button class="project-create-button" :icon="Plus" title="新建项目" aria-label="新建项目" circle @click="router.push('/projects?create=1')" />
      </div>

      <div class="project-identity">
        <strong>{{ project?.name || 'API 工作台' }}</strong>
        <span>{{ enabledSources.length }} 个启用来源 · {{ filteredOperations.length }} 个接口</span>
      </div>

      <el-input v-model="operationSearchKeyword" clearable placeholder="搜索接口、路径、说明" class="tree-search">
        <template #prefix>
          <Search :size="14" />
        </template>
      </el-input>

      <div class="operation-tree">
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
                :class="{ active: activeOperationKey === operation.key }"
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

    <section class="api-doc-stage">
      <header class="api-topbar">
        <div class="open-tabs-shell">
          <div class="open-tabs" aria-label="已打开接口">
            <button
              v-for="tab in openTabs"
              :key="tab.key"
              class="open-tab"
              :class="{ active: tab.key === activeOperationKey }"
              :title="tab.title"
              @click="activeOperationKey = tab.key"
            >
              <span class="method-badge compact" :class="`method-${tab.method.toLowerCase()}`">{{ tab.method }}</span>
              <span>{{ tab.title }}</span>
              <X :size="13" class="open-tab-close" @click.stop="closeTab(tab.key)" />
            </button>
            <span v-if="!openTabs.length" class="topbar-placeholder">选择左侧接口开始查看</span>
          </div>
          <el-dropdown trigger="click" placement="bottom-end" :disabled="!openTabs.length" @command="handleOpenTabCommand">
            <el-button :icon="MoreHorizontal" title="标签操作" aria-label="标签操作" circle :disabled="!openTabs.length" />
            <template #dropdown>
              <el-dropdown-menu>
                <el-dropdown-item command="close-all">关闭全部标签页</el-dropdown-item>
                <el-dropdown-item command="close-current" :disabled="!activeOperationKey">关闭当前标签页</el-dropdown-item>
                <el-dropdown-item command="close-others" :disabled="openTabs.length <= 1">关闭其它标签页</el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
        </div>

        <div class="topbar-actions">
          <div class="base-environment-control">
            <el-select
              v-model="baseAccessSourceId"
              class="environment-select"
              placeholder="基础环境"
              @change="changeBaseSource"
              @visible-change="handleBaseEnvironmentVisibleChange"
            >
              <template #prefix>
                <Server :size="14" class="topbar-select-icon" />
              </template>
              <el-option v-for="source in enabledSources" :key="source.id" :label="source.name" :value="String(source.id)">
                <div class="environment-option">
                  <span class="environment-option-label">{{ source.name }}</span>
                  <span class="environment-option-indicator" :title="heartbeatStatusTitle(source)" aria-hidden="true">
                    <LoaderCircle v-if="sourceHeartbeatLoading" :size="12" class="environment-status-spinner" />
                    <span
                      v-else
                      class="environment-status-dot"
                      :class="heartbeatStatusClass(source)"
                    ></span>
                  </span>
                </div>
              </el-option>
            </el-select>
            <span
              v-if="baseAccessSource"
              class="environment-option-indicator environment-status-current"
              :title="heartbeatStatusTitle(baseAccessSource)"
              aria-hidden="true"
            >
              <LoaderCircle v-if="sourceHeartbeatLoading" :size="12" class="environment-status-spinner" />
              <span
                v-else
                class="environment-status-dot"
                :class="heartbeatStatusClass(baseAccessSource)"
              ></span>
            </span>
          </div>
          <el-select v-model="activeTokenId" class="token-select" placeholder="Token 用户" @change="changeActiveToken">
            <template #prefix>
              <UserRoundCog :size="14" class="topbar-select-icon" />
            </template>
            <el-option v-for="profile in tokenProfiles" :key="profile.id" :label="profile.name" :value="profile.id" />
          </el-select>
          <div class="topbar-icon-actions">
            <el-button :icon="KeyRound" title="管理 Token" aria-label="管理 Token" circle @click="openTokenDrawer" />
            <el-button :icon="Settings" title="项目设置" aria-label="项目设置" circle @click="openConfigDrawer" />
            <el-button :icon="FileJson2" title="Swagger JSON" aria-label="Swagger JSON" circle @click="openJsonDrawer" />
            <el-button :icon="RefreshCw" title="刷新文档" aria-label="刷新文档" circle :loading="loadingDocument" @click="loadDocument(true)" />
          </div>
        </div>
      </header>

      <main v-loading="loadingDocument" class="endpoint-canvas">
        <el-alert v-if="previewError" :title="previewError" type="error" show-icon :closable="false" class="workbench-alert" />

        <section v-if="activeOperation" class="endpoint-panel">
          <div class="endpoint-head">
            <div>
              <h1 :title="operationTitle(activeOperation)">{{ operationTitle(activeOperation) }}</h1>
              <div class="endpoint-route">
                <span class="method-badge" :class="`method-${activeOperation.method.toLowerCase()}`">{{ activeOperation.method }}</span>
                <code :title="activeOperation.path">{{ activeOperation.path }}</code>
              </div>
              <p>{{ activeOperation.description || '-' }}</p>
            </div>
            <div class="endpoint-meta">
              <div v-if="activeOperationSources.length" class="endpoint-source-switch" role="tablist" aria-label="接口环境切换">
                <button
                  v-for="source in activeOperationSources"
                  :key="source.id"
                  type="button"
                  class="endpoint-source-option"
                  :class="{ active: source.id === activeSoftSourceId }"
                  :aria-pressed="source.id === activeSoftSourceId"
                  @click="changeAccessSource(source.id)"
                >
                  {{ source.name }}
                </button>
              </div>
              <el-tag v-if="activeRoutePrefix" effect="plain" type="info">{{ activeRoutePrefix }}</el-tag>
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
                      <h2>入参</h2>
                      <span>请求 Header、Body 结构与 JSON 示例</span>
                    </div>
                    <div class="docs-section-actions">
                      <span class="docs-section-summary">
                        {{ activeOperation.headerParameters.length }} 个 Header · {{ formatMediaTypes(activeOperation.requestBodyTypes, '无 Body') }}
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
                      <div class="section-title">
                        <h2>Header 参数</h2>
                        <span>{{ activeOperation.headerParameters.length }} 项</span>
                      </div>
                      <el-table v-if="activeOperation.headerParameters.length" :data="activeOperation.headerParameters" size="small">
                        <el-table-column prop="name" label="参数名" min-width="150" show-overflow-tooltip />
                        <el-table-column prop="schemaType" label="类型" width="110" show-overflow-tooltip />
                        <el-table-column prop="required" label="必填" width="72">
                          <template #default="{ row }">{{ row.required ? '是' : '否' }}</template>
                        </el-table-column>
                        <el-table-column prop="description" label="描述" min-width="180" show-overflow-tooltip>
                          <template #default="{ row }">{{ row.description || '-' }}</template>
                        </el-table-column>
                      </el-table>
                      <p v-else class="empty-line">没有 Header 参数。</p>

                      <div class="section-title body-title">
                        <h2>Body 参数</h2>
                        <span :title="activeOperation.requestBodyTypes.join(', ')">{{ formatMediaTypes(activeOperation.requestBodyTypes) }}</span>
                      </div>
                      <div v-if="activeOperation.requestBodySchema" class="schema-model">
                        <el-tree
                          :data="[activeOperation.requestBodySchema]"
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

                    <section class="docs-example-column">
                      <div class="section-title">
                        <h2>JSON 示例</h2>
                        <el-button :icon="Copy" title="复制入参示例" aria-label="复制入参示例" circle @click="copyText(activeBodyExample)" />
                      </div>
                      <pre class="json-preview light">{{ activeBodyExample }}</pre>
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
                      <span>响应 Header、Body 结构与 JSON 示例</span>
                    </div>
                    <div class="docs-section-actions">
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
                      <el-tag v-else-if="activeResponse" effect="plain" type="primary">{{ activeResponse.code }}</el-tag>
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
                          <code>{{ activeResponse.code }}</code>
                          <span>{{ activeResponse.description }}</span>
                        </div>

                        <div class="section-title">
                          <h2>Header 参数</h2>
                          <span>{{ activeResponse.headers.length }} 项</span>
                        </div>
                        <el-table v-if="activeResponse.headers.length" :data="activeResponse.headers" size="small">
                          <el-table-column prop="name" label="参数名" min-width="150" show-overflow-tooltip />
                          <el-table-column prop="schemaType" label="类型" width="110" show-overflow-tooltip />
                          <el-table-column prop="description" label="描述" min-width="180" show-overflow-tooltip>
                            <template #default="{ row }">{{ row.description || '-' }}</template>
                          </el-table-column>
                        </el-table>
                        <p v-else class="empty-line">没有响应 Header。</p>

                        <div class="section-title body-title">
                          <h2>Body 参数</h2>
                          <span :title="activeResponse.mediaTypes.join(', ')">{{ formatMediaTypes(activeResponse.mediaTypes) }}</span>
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

                      <section class="docs-example-column">
                        <div class="section-title">
                          <h2>JSON 示例</h2>
                          <el-button
                            :icon="Copy"
                            title="复制出参示例"
                            aria-label="复制出参示例"
                            circle
                            :disabled="!activeResponse.hasContent"
                            @click="copyText(activeResponseExample)"
                          />
                        </div>
                        <pre v-if="activeResponse.hasContent" class="json-preview light">{{ activeResponseExample }}</pre>
                        <div v-else class="docs-empty-panel">当前响应没有 JSON 内容。</div>
                      </section>
                    </template>
                    <div v-else class="docs-empty-panel docs-empty-panel-wide">当前接口没有响应定义。</div>
                  </div>
                </section>
              </div>
            </el-tab-pane>

            <el-tab-pane label="调试" name="debug">
              <section
                ref="debugShellRef"
                class="debug-shell"
                tabindex="0"
                @mousedown.capture="handleDebugShellMouseDown"
                @click.capture="handleDebugShellClick"
                @keydown.capture="handleDebugShellKeydown"
              >
                <div class="debug-route">
                  <div class="debug-route-main">
                    <span class="method-badge" :class="`method-${activeOperation.method.toLowerCase()}`">{{ activeOperation.method }}</span>
                    <code class="debug-route-environment" :title="activeRequestRoute.environment">{{ activeRequestRoute.environment }}</code>
                    <code class="debug-route-path" :title="activeRequestRoute.path">{{ activeRequestRoute.path }}</code>
                  </div>
                  <div class="debug-route-actions">
                    <el-button :icon="Copy" title="复制完整路由" aria-label="复制完整路由" circle @click="copyText(activeRequestRoute.full)" />
                    <el-button @click="resetRequestForm(activeOperation)">重置实例</el-button>
                    <el-button :icon="TerminalSquare" @click="copyCurl(activeOperation)">复制 curl</el-button>
                    <el-button type="primary" :icon="Send" :loading="activeRequestState?.loading" @click="sendRequest(activeOperation)">
                      发送
                    </el-button>
                  </div>
                </div>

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

                    <div class="request-input-group">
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
                      <el-tag v-if="activeRequestState?.status" :type="responseTagType(activeRequestState.status)">
                        {{ activeRequestState.status }}
                      </el-tag>
                    </div>
                    <el-alert v-if="activeRequestState?.error" :title="activeRequestState.error" type="error" show-icon :closable="false" />
                    <pre v-else-if="activeRequestState?.response" class="json-preview light response-body">{{ activeRequestState.response }}</pre>
                    <el-empty v-else description="尚未发送请求" :image-size="72" />
                  </section>
                </div>
              </section>
            </el-tab-pane>
          </el-tabs>
        </section>

        <el-empty v-else description="从左侧选择一个接口" :image-size="90" />
      </main>
    </section>

    <el-drawer v-model="configDrawerVisible" title="项目设置" size="min(760px, 100vw)" class="project-settings-drawer">
      <el-tabs v-model="activeConfigTab">
        <el-tab-pane label="Swagger 来源" name="sources">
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
        <el-tab-pane label="Header 过滤" name="headers">
          <el-select
            v-model="headerFilterDraft"
            multiple
            filterable
            allow-create
            default-first-option
            clearable
            class="header-filter-select"
            placeholder="输入 Header 名称后回车"
          >
            <el-option v-for="name in knownHeaderNames" :key="name" :label="name" :value="name" />
          </el-select>
          <div class="header-filter-actions">
            <el-button type="primary" @click="saveHeaderFilters">保存 Header 过滤</el-button>
          </div>
        </el-tab-pane>
        <el-tab-pane label="Token 配置" name="tokens">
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
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useRouter } from 'vue-router';
import { ElMessage, ElMessageBox } from 'element-plus';
import {
  ArrowLeft,
  Check,
  ChevronDown,
  Copy,
  Eye,
  EyeOff,
  FileJson2,
  HelpCircle,
  KeyRound,
  LoaderCircle,
  Minus,
  MoreHorizontal,
  Plus,
  RefreshCw,
  Search,
  Send,
  Server,
  Settings,
  TerminalSquare,
  UserRoundCog,
  X
} from 'lucide-vue-next';
import { api, type Project, type SwaggerSource } from '../api/client';
import BodyJsonEditor from '../components/BodyJsonEditor.vue';
import { readJsonStorage, writeJsonStorage } from '../utils/browserCache';
import { formatDateTime } from '../utils/dateTime';
import { createUuid } from '../utils/uuid';

const props = defineProps<{ id: string }>();
const detailModeStorageKey = 'swagger-translation:detail-mode';
const workbenchCacheVersion = 1;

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
  status?: 'checking' | 'saving' | 'testing-authenticator' | 'ok' | 'error';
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
  detailMode: 'docs' | 'debug';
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
  workspaceDefaultSourceId: string;
  activeOperationKey: string;
  activeOperationAggregateKey: string;
  openTabs: OpenTabState[];
  operationSearchKeyword: string;
  collapsedGroups: string[];
  requestForms: Record<string, RequestForm>;
}

const router = useRouter();
const projectId = computed(() => Number(props.id));
const project = ref<Project | null>(null);
const sources = ref<SwaggerSource[]>([]);
const sourceDocuments = ref<Record<string, Record<string, unknown>>>({});
const previewError = ref('');
const loadingDocument = ref(false);
const workspaceDefaultSourceId = ref('');
const activeOperationKey = ref('');
const openTabs = ref<OpenTabState[]>([]);
const defaultDetailMode = ref<'docs' | 'debug'>(readStoredDetailMode());
const operationSearchKeyword = ref('');
const collapsedGroups = ref<Set<string>>(new Set());
const requestDocsExpanded = ref(true);
const responseDocsExpanded = ref(true);
const selectedResponseCodes = ref<Record<string, string>>({});
const requestForms = ref<Record<string, RequestForm>>({});
const requestStates = ref<Record<string, RequestState>>({});
const bodySyntaxError = ref('');
const tokenProfiles = ref<TokenProfile[]>([]);
const activeTokenId = ref('');
const tokenEditingSourceId = ref('');
const tokenImportSourceId = ref('');
const configDrawerVisible = ref(false);
const jsonDrawerVisible = ref(false);
const activeConfigTab = ref('sources');
const configSourcesLoading = ref(false);
const sourceDrafts = ref<SourceDraft[]>([]);
const headerFilterNames = ref<string[]>([]);
const headerFilterDraft = ref<string[]>([]);
const debugShellRef = ref<HTMLElement | null>(null);
const visibleTokenIds = ref<Record<string, boolean>>({});
const commonHeaderFilters = ['Authorization', 'Content-Type', 'Accept', 'Host', 'Connection', 'User-Agent', 'Cookie'];
const httpMethods = ['get', 'post', 'put', 'delete', 'patch', 'head', 'options', 'trace'];
const pendingWorkbenchCache = ref<WorkbenchCache | null>(null);
const sourceHeartbeatLoading = ref(false);
const workbenchCacheHydrated = ref(false);
let workbenchCacheWriteTimer: number | null = null;

const enabledSources = computed(() => sources.value.filter((source) => source.enabled));
const sourceById = computed(() => new Map(enabledSources.value.map((source) => [String(source.id), source])));
const tokenEditingSourceAuthenticatorEnabled = computed(() =>
  sourceById.value.get(tokenEditingSourceId.value)?.authenticatorType === 'SSO_TWO_STEP'
);
const activeToken = computed(() => tokenProfiles.value.find((item) => item.id === activeTokenId.value) ?? tokenProfiles.value[0]);
const activeTab = computed(() => openTabs.value.find((tab) => tab.key === activeOperationKey.value) ?? null);
const workspaceDetailMode = computed({
  get: () => activeTab.value?.detailMode ?? defaultDetailMode.value,
  set: (value: 'docs' | 'debug') => {
    if (activeTab.value) {
      activeTab.value.detailMode = value;
    }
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
const activeBodyExample = computed(() => JSON.stringify(activeOperation.value?.requestBodyExample ?? {}, null, 2));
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
const activeRoutePrefix = computed(() => resolveRoutePrefixForOperation(activeOperation.value, activeAccessSource.value));
const activeOperationSources = computed(() => {
  const operation = activeAggregateOperation.value;
  if (!operation) {
    return [];
  }
  return uniqueStrings(operation.sourceIds)
    .map((sourceId) => sourceById.value.get(sourceId))
    .filter((source): source is SwaggerSource => Boolean(source))
    .sort((a, b) => (b.weight ?? 0) - (a.weight ?? 0) || a.name.localeCompare(b.name, 'zh-CN'))
    .map((source) => ({ id: String(source.id), name: source.name }));
});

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

const knownHeaderNames = computed(() => {
  const names = new Set<string>();
  apiOperations.value.forEach((operation) => operation.parameters
    .filter((parameter) => parameter.in === 'header')
    .forEach((parameter) => names.add(parameter.name)));
  commonHeaderFilters.forEach((name) => names.add(name));
  return Array.from(names).filter(Boolean).sort((a, b) => a.localeCompare(b, 'zh-CN'));
});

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
  project.value = await api.getProject(projectId.value);
  sources.value = sortSourcesByWeight(await api.listSources(projectId.value));
  pendingWorkbenchCache.value = readWorkbenchCache(projectId.value);
  applyWorkbenchCacheBasics(pendingWorkbenchCache.value);
  workspaceDefaultSourceId.value = normalizeStoredSourceId(workspaceDefaultSourceId.value);
  tokenEditingSourceId.value = activeSoftSourceId.value;
  headerFilterNames.value = readHeaderFilters();
  headerFilterDraft.value = [...headerFilterNames.value];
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

function handleBaseEnvironmentVisibleChange(visible: boolean) {
  if (!visible) {
    return;
  }
  void refreshSourceHeartbeats();
}

async function loadDocument(refresh = false) {
  loadingDocument.value = true;
  previewError.value = '';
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
  workspaceDefaultSourceId.value = nextSourceId;
  if (!activeTab.value) {
    tokenEditingSourceId.value = nextSourceId;
    loadTokenProfiles(nextSourceId);
  }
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

function closeTab(key: string) {
  openTabs.value = openTabs.value.filter((tab) => tab.key !== key);
  if (activeOperationKey.value === key) {
    activeOperationKey.value = openTabs.value.at(-1)?.key ?? '';
  }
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
    environment: root.environment ? `${root.environment.replace(/\/+$/, '')}/` : '',
    path: path || '/'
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
      body: operation.requestBodyExample ? JSON.stringify(operation.requestBodyExample, null, 2) : ''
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
    const response = await api.debugRequest(projectId.value, {
      sourceId: activeAccessSource.value.id,
      method: operation.method,
      path: operation.path.replace(/\{([^}]+)\}/g, (_, name: string) => form.path[name] || `{${name}}`),
      query: form.query,
      headers: normalizeOutgoingHeaders(form.headers),
      body: includeBody ? form.body : ''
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
  if (form.body.trim() && supportsRequestBody(operation.method)) {
    parts.push(`  -H "Content-Type: application/json"`);
    parts.push(`  --data '${form.body.replace(/'/g, "'\\''")}'`);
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
  headerFilterDraft.value = [...headerFilterNames.value];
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

async function saveHeaderFilters() {
  headerFilterNames.value = normalizeHeaderFilterList(headerFilterDraft.value);
  if (!project.value) {
    return;
  }
  project.value = await api.updateProject(projectId.value, {
    name: project.value.name,
    description: project.value.description,
    basePath: project.value.basePath,
    headerFilters: JSON.stringify(headerFilterNames.value)
  });
  localStorage.removeItem(headerFilterStorageKey(projectId.value));
  await loadDocument(true);
  ElMessage.success('Header 过滤已保存');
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
  return window.location.origin;
}

function absoluteApiUrl(path: string) {
  return `${apiOrigin()}${path}`;
}

function swagger2JsonRoute(sourceId: number) {
  return `/api/projects/${projectId.value}/sources/${sourceId}/swagger2-json`;
}

function swagger3JsonRoute(sourceId: number) {
  return `/api/projects/${projectId.value}/swagger3-json?sourceId=${sourceId}`;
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
  return merged;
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
  for (const [key, value] of Object.entries(headers)) {
    const trimmedKey = key.trim();
    if (!trimmedKey) {
      continue;
    }
    const normalizedKey = normalizeHeaderName(trimmedKey);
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

function tokenStorageKey(projectIdValue: number, sourceId: string) {
  return `swagger-translation:tokens:${projectIdValue}:${sourceId || 'default'}`;
}

function readHeaderFilters(): string[] {
  if (project.value?.headerFilters != null) {
    return parseHeaderFilters(project.value.headerFilters);
  }
  const legacyFilters = parseHeaderFilters(localStorage.getItem(headerFilterStorageKey(projectId.value)));
  if (legacyFilters.length) {
    return legacyFilters;
  }
  return [];
}

function headerFilterStorageKey(projectIdValue: number) {
  return `swagger-translation:header-filters:${projectIdValue}`;
}

function parseHeaderFilters(raw?: string | null) {
  if (!raw) {
    return [];
  }
  try {
    return normalizeHeaderFilterList(JSON.parse(raw) as string[]);
  } catch {
    return [];
  }
}

function normalizeHeaderFilterList(values: string[]) {
  return Array.from(new Set(values.map((item) => item.trim()).filter(Boolean)));
}

function filterHeaderParameters(parameters: ApiParameter[]) {
  const filters = new Set(headerFilterNames.value.map((name) => name.toLowerCase()));
  return parameters.filter((parameter) => parameter.in !== 'header' || !filters.has(parameter.name.toLowerCase()));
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
  return buildSchemaNode(value, schemaDisplayName(value, schema, fallbackName), false, 'root', new Set(), 0, document);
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

function responseTagType(status?: number) {
  if (!status) {
    return 'info';
  }
  return status >= 200 && status < 300 ? 'success' : 'danger';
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
  await loadAll();
  await loadDocument();
});

onBeforeUnmount(() => {
  if (workbenchCacheWriteTimer !== null) {
    window.clearTimeout(workbenchCacheWriteTimer);
    workbenchCacheWriteTimer = null;
  }
  persistWorkbenchCache();
});

watch(defaultDetailMode, (mode) => {
  localStorage.setItem(detailModeStorageKey, mode);
});

watch(
  [workspaceDefaultSourceId, activeOperationKey, openTabs, operationSearchKeyword, collapsedGroups, requestForms],
  schedulePersistWorkbenchCache,
  { deep: true }
);

function readStoredDetailMode(): 'docs' | 'debug' {
  const stored = localStorage.getItem(detailModeStorageKey);
  return stored === 'debug' ? 'debug' : 'docs';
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

.endpoint-source-switch {
  display: inline-flex;
  align-items: center;
  padding: 2px;
  border: 1px solid #d8def5;
  border-radius: 999px;
  background: #f6f8ff;
}

.endpoint-source-option {
  height: 28px;
  padding: 0 12px;
  border: 0;
  border-radius: 999px;
  background: transparent;
  color: #5f6b85;
  font-size: 13px;
  line-height: 28px;
  cursor: pointer;
  transition: background-color 0.2s ease, color 0.2s ease, box-shadow 0.2s ease;
}

.endpoint-source-option:hover {
  color: #3f4b68;
}

.endpoint-source-option.active {
  background: #6d5dfc;
  color: #ffffff;
  box-shadow: 0 1px 2px rgba(109, 93, 252, 0.22);
}

.endpoint-source-option:focus-visible {
  outline: 2px solid rgba(109, 93, 252, 0.28);
  outline-offset: 1px;
}
</style>
