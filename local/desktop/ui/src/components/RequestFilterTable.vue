<template>
  <div class="request-filter-editor">
    <el-table :data="modelValue" size="small" class="request-filter-table" row-key="id">
      <el-table-column label="定位路径" min-width="260">
        <template #default="{ row }">
          <el-input
            :model-value="row.path"
            placeholder="例如 header.version 或 body.data.test"
            @update:model-value="updateRow(row.id, { path: String($event) })"
            @change="normalizeRow(row.id)"
          />
        </template>
      </el-table-column>
      <el-table-column label="范围" width="100">
        <template #default="{ row }">
          <el-tag :type="filterScope(row) === 'body' ? 'success' : 'info'" effect="plain">
            {{ filterScope(row) === 'body' ? 'Body' : 'Header' }}
          </el-tag>
        </template>
      </el-table-column>
      <el-table-column label="预览" min-width="220" show-overflow-tooltip>
        <template #default="{ row }">{{ previewText(row) }}</template>
      </el-table-column>
      <el-table-column label="状态" width="86" align="center">
        <template #default="{ row }">
          <el-switch
            :model-value="row.enabled"
            inline-prompt
            active-text="启"
            inactive-text="停"
            @update:model-value="updateRow(row.id, { enabled: Boolean($event) })"
          />
        </template>
      </el-table-column>
      <el-table-column label="操作" width="72" align="right">
        <template #default="{ row }">
          <el-button :icon="Trash2" circle title="删除过滤" aria-label="删除过滤" @click="removeRow(row.id)" />
        </template>
      </el-table-column>
    </el-table>
    <div class="request-filter-table-footer">
      <span class="request-filter-hint">按字段路径过滤请求预览与调试数据，规则保存后立即生效。</span>
      <el-button type="primary" plain :icon="Plus" @click="addRow">新增过滤</el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Plus, Trash2 } from 'lucide-vue-next';
import { filterScope as resolveFilterScope, normalizeRequestFilterPath, type RequestFilter } from '../utils/requestFilters';

const props = defineProps<{
  modelValue: RequestFilter[];
  preview?: (rule: RequestFilter) => string;
}>();

const emit = defineEmits<{ 'update:modelValue': [value: RequestFilter[]] }>();

function filterScope(rule: unknown) {
  return resolveFilterScope(rule as RequestFilter);
}

function previewText(rule: unknown) {
  const target = rule as RequestFilter;
  return props.preview?.(target) || target.path || '-';
}

function updateRow(id: string, patch: Partial<RequestFilter>) {
  emit('update:modelValue', props.modelValue.map((rule) => rule.id === id ? { ...rule, ...patch } : rule));
}

function normalizeRow(id: string) {
  const target = props.modelValue.find((rule) => rule.id === id);
  if (!target) return;
  updateRow(id, { path: normalizeRequestFilterPath(target.path) });
}

function addRow() {
  emit('update:modelValue', [
    ...props.modelValue,
    { id: `request-filter-${Date.now()}`, path: 'header.', enabled: true }
  ]);
}

function removeRow(id: unknown) {
  emit('update:modelValue', props.modelValue.filter((rule) => rule.id !== String(id)));
}
</script>

<style scoped>
.request-filter-editor { display: grid; gap: 10px; }
.request-filter-table { width: 100%; }
.request-filter-table-footer { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.request-filter-hint { color: var(--text-muted); font-size: 12px; }
@media (max-width: 720px) {
  .request-filter-table-footer { align-items: stretch; flex-direction: column; }
  .request-filter-table-footer .el-button { align-self: flex-start; }
}
</style>
