import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import Components from 'unplugin-vue-components/vite';
import { ElementPlusResolver } from 'unplugin-vue-components/resolvers';

export default defineConfig({
  base: './',
  plugins: [vue(), Components({ resolvers: [ElementPlusResolver()] })],
  server: {
    host: '127.0.0.1',
    port: 5500,
    strictPort: true
  },
  build: {
    rollupOptions: {
      output: {
        manualChunks: {
          'vue-vendor': ['vue', 'vue-router'],
          'vue-flow': ['@vue-flow/core']
        }
      }
    }
  }
});
