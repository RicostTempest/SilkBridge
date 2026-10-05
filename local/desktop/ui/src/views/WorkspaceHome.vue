<template>
  <main class="workspace-home" v-loading="loading">
    <div class="workspace-home-mark"><BriefcaseBusiness :size="18" /></div>
    <p class="workspace-home-label">SILKBRIDGE</p>
    <h1>正在打开工作区</h1>
  </main>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { BriefcaseBusiness } from 'lucide-vue-next';
import { api } from '../api/client';

const router = useRouter();
const loading = ref(true);
const activeWorkspaceKey = 'swagger-translation:active-project';

onMounted(async () => {
  try {
    const projects = await api.listProjects();
    const savedId = Number(localStorage.getItem(activeWorkspaceKey));
    const active = projects.find((project) => project.id === savedId) ?? projects[0];
    if (active) {
      localStorage.setItem(activeWorkspaceKey, String(active.id));
      // The startup page runs inside the configured main window. Creating a
      // second native window here makes every application launch duplicate.
      await router.replace(`/projects/${active.id}`);
    } else {
      await router.replace('/projects');
    }
  } catch {
    await router.replace('/projects');
  } finally {
    loading.value = false;
  }
});
</script>

<style scoped>
.workspace-home {
  display: grid;
  min-height: 100%;
  place-content: center;
  justify-items: center;
  gap: 12px;
  background: #f7f8fa;
  color: #475569;
}

.workspace-home-mark {
  display: grid;
  width: 42px;
  height: 42px;
  place-items: center;
  border: 1px solid #d9dee7;
  border-radius: 8px;
  background: #fff;
  color: #367c72;
}

.workspace-home-label {
  margin: 0;
  color: #778294;
  font-size: 11px;
  font-weight: 700;
}

h1 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
}
</style>
