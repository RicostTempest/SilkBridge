<template>
  <WindowChrome>
    <RouterView :key="route.fullPath" />
  </WindowChrome>
</template>

<script setup lang="ts">
import { watch } from 'vue';
import { useRoute } from 'vue-router';
import WindowChrome from './components/WindowChrome.vue';

const route = useRoute();
const activeWorkspaceKey = 'swagger-translation:active-project';

watch(
  () => route.params.id,
  (id) => {
    if (typeof id === 'string' && /^\d+$/.test(id)) {
      localStorage.setItem(activeWorkspaceKey, id);
    }
  },
  { immediate: true }
);
</script>
