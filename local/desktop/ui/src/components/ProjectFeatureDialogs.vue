<template>
  <el-dialog v-model="visible" title="项目设置" width="min(1100px, 95vw)" append-to-body destroy-on-close>
    <div class="feature-settings"><SettingsWorkspace :model-value="visible" :project="project" :initial-section="initialSection" @update:model-value="visible = $event" /></div>
  </el-dialog>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import type { Project } from '../api/client';
import SettingsWorkspace from './SettingsWorkspace.vue';

const props = defineProps<{ project: Project | null; environment: boolean; headers: boolean; auth: boolean }>();
const emit = defineEmits<{ 'update:environment': [value: boolean]; 'update:headers': [value: boolean]; 'update:auth': [value: boolean] }>();
const initialSection = computed(() => props.auth ? 'auth' : props.headers ? 'headers' : 'environment');
const visible = computed({
  get: () => props.environment || props.headers || props.auth,
  set: (value: boolean) => {
    if (!value) { emit('update:environment', false); emit('update:headers', false); emit('update:auth', false); }
  }
});
</script>

<style scoped>
.feature-settings { height: min(72vh, 800px); }
</style>
