import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [svelte()],
  build: { target: 'safari15' },
  // Tauri expects the dev server on this exact port.
  server: { port: 1420, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
})
