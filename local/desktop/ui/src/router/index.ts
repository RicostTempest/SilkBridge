import { createRouter, createWebHistory } from 'vue-router';
const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', component: () => import('../views/WorkspaceHome.vue') },
    { path: '/projects', component: () => import('../views/ProjectsView.vue') },
    { path: '/projects/:id', component: () => import('../views/ProjectDetailView.vue'), props: true },
    { path: '/projects/:id/flows', component: () => import('../views/FlowsView.vue'), props: true }
  ]
});

export default router;
