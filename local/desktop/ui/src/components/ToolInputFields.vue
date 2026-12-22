<template>
  <div class="tool-call-inputs">
    <p class="input-note">调用输入 · 使用插件时填写，不写入参数方案</p>
    <div class="input-grid" :class="{ 'single-input': fields.length === 1 }">
      <label v-for="field in fields" :key="field.key">
        <span>{{ field.label }}<b v-if="field.required"> *</b></span>
        <small>外部输入 · input.{{ field.key }} · {{ field.required ? '必填' : '可选' }}</small>
        <el-switch v-if="field.type === 'boolean' && !expressions" :model-value="Boolean(values[field.key])" @update:model-value="update(field.key, Boolean($event))" />
        <el-input-number v-else-if="field.type === 'number' && !expressions" :model-value="typeof values[field.key] === 'number' ? Number(values[field.key]) : undefined" @update:model-value="update(field.key, $event)" />
        <el-input v-else :model-value="String(values[field.key] ?? '')" :type="field.type === 'secret' ? 'password' : 'text'" :show-password="field.type === 'secret'" :placeholder="field.description || field.label" @update:model-value="update(field.key, $event)" />
      </label>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import type { ToolParameter } from '../api/client';
import { withInputDefaults } from '../utils/toolInputs';
const props = defineProps<{ fields: ToolParameter[]; modelValue: Record<string, unknown>; expressions?: boolean }>();
const emit = defineEmits<{ 'update:modelValue': [value: Record<string, unknown>] }>();
const values = computed(() => withInputDefaults(props.fields, props.modelValue));
function update(key: string, value: unknown) {
  const next = { ...values.value };
  if (value === undefined) delete next[key]; else next[key] = value;
  emit('update:modelValue', next);
}
</script>

<style scoped>
.input-note, label small { color: var(--text-muted, #8b96a6); font-size: 12px; line-height: 1.5; }
.input-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.input-grid.single-input { grid-template-columns: 1fr; }
label { display: flex; flex-direction: column; gap: 5px; min-width: 0; color: var(--text-secondary); font-size: 12px; }
label b { color: #df5364; }
@media (max-width: 700px) { .input-grid { grid-template-columns: 1fr; } }
</style>
