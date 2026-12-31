import { defineConfig } from 'vite';

export default defineConfig({
  base: './',
  clearScreen: false,
  server: {
    host: '0.0.0.0',
    port: 1430,
    strictPort: true,
    allowedHosts: true,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  preview: {
    host: '0.0.0.0',
    port: 1430,
    strictPort: true,
    allowedHosts: true,
  },
  build: {
    target: ['es2021', 'chrome105', 'safari15'],
    minify: 'esbuild',
    sourcemap: false,
    outDir: 'dist',
    emptyOutDir: true,
  },
});
