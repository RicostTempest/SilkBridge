<template>
  <el-dialog
    v-model="visible"
    title="项目管理"
    width="760px"
    append-to-body
    class="workspace-picker-dialog"
    @closed="emit('closed')"
  >
    <div class="workspace-picker-head">
      <div>
        <strong>选择一个项目</strong>
        <p>每个项目拥有独立的数据、接口文档和调试状态。</p>
      </div>
      <el-button :icon="RefreshCw" circle title="刷新项目" aria-label="刷新项目" :loading="loading" @click="loadProjects" />
    </div>

    <div v-loading="loading" class="workspace-picker-grid">
      <article v-for="project in projects" :key="project.id" class="workspace-picker-card" :class="{ 'is-active': project.id === activeProjectId }">
        <div class="workspace-card-icon"><img src="/favicon.png" alt="" /></div>
        <div class="workspace-card-content">
          <strong :title="project.name">{{ project.name }}</strong>
          <span>{{ project.description || '未填写项目说明' }}</span>
          <small>{{ project.basePath || '默认路由前缀未设置' }}</small>
        </div>
        <div class="workspace-card-actions">
          <el-tooltip content="当前窗口打开" placement="top">
            <el-button type="primary" circle :icon="ArrowRight" aria-label="当前窗口打开" @click="openCurrent(project)" />
          </el-tooltip>
          <el-tooltip content="独立窗口打开" placement="top">
            <el-button circle :icon="ExternalLink" aria-label="独立窗口打开" @click="openSeparate(project)" />
          </el-tooltip>
          <el-tooltip content="编辑项目" placement="top">
            <el-button circle :icon="Pencil" aria-label="编辑项目" @click="editProject(project)" />
          </el-tooltip>
        </div>
      </article>
      <el-empty v-if="!loading && !projects.length" description="还没有项目，请先新建一个项目" />
    </div>

    <template #footer>
      <el-button @click="createProject"><Plus :size="15" />新建项目</el-button>
      <el-button @click="visible = false">关闭</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import { ElMessage } from 'element-plus';
import { ArrowRight, ExternalLink, Pencil, Plus, RefreshCw } from 'lucide-vue-next';
import { api, type Project } from '../api/client';
import { openProjectWindow } from '../utils/projectWindows';

const props = defineProps<{ modelValue: boolean; activeProjectId?: number | null }>();
const emit = defineEmits<{ 'update:modelValue': [value: boolean]; create: []; edit: [project: Project]; closed: []; opened: [project: Project, mode: 'current' | 'window'] }>();
const visible = ref(props.modelValue);
const loading = ref(false);
const projects = ref<Project[]>([]);

watch(() => props.modelValue, (value) => { visible.value = value; if (value) void loadProjects(); });
watch(visible, (value) => emit('update:modelValue', value));

async function loadProjects() {
  loading.value = true;
  try { projects.value = await api.listProjects(); } finally { loading.value = false; }
}

async function openCurrent(project: Project) {
  visible.value = false;
  emit('opened', project, 'current');
}

function createProject() {
  visible.value = false;
  emit('create');
}

function editProject(project: Project) {
  visible.value = false;
  emit('edit', project);
}

async function openSeparate(project: Project) {
  if (!(await openProjectWindow(project.id, `API 工作台 · ${project.name}`))) {
    ElMessage.warning('当前环境不支持独立窗口，已改为当前窗口打开');
    visible.value = false;
    emit('opened', project, 'current');
    return;
  }
  visible.value = false;
  emit('opened', project, 'window');
}

void loadProjects();
</script>

<style scoped>
.workspace-picker-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; margin-bottom: 14px; }
.workspace-picker-head strong { color: var(--text-primary); font-size: 15px; }
.workspace-picker-head p { margin: 4px 0 0; color: var(--text-muted); font-size: 12px; }
.workspace-picker-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; min-height: 140px; }
.workspace-picker-card { display: grid; grid-template-columns: 38px minmax(0, 1fr); gap: 10px; padding: 14px; border: 1px solid var(--border-default); border-radius: 9px; background: #fff; transition: border-color 160ms ease, box-shadow 160ms ease; }
.workspace-picker-card:hover, .workspace-picker-card.is-active { border-color: #b9abff; box-shadow: 0 4px 14px rgba(70, 54, 150, .08); }
.workspace-card-icon { display: grid; width: 38px; height: 38px; place-items: center; overflow: hidden; border: 1px solid #dfe4eb; border-radius: 9px; background: #f8fafc; }
.workspace-card-icon img { width: 28px; height: 28px; object-fit: contain; }
.workspace-card-content { min-width: 0; }
.workspace-card-content strong, .workspace-card-content span, .workspace-card-content small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.workspace-card-content strong { color: var(--text-primary); font-size: 14px; }
.workspace-card-content span { margin-top: 4px; color: var(--text-secondary); font-size: 12px; }
.workspace-card-content small { margin-top: 5px; color: var(--text-muted); font-size: 11px; }
.workspace-card-actions { grid-column: 1 / -1; display: flex; justify-content: flex-end; gap: 4px; margin-top: 4px; }
@media (max-width: 680px) { .workspace-picker-grid { grid-template-columns: 1fr; } }
</style>
