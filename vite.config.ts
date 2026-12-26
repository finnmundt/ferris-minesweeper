import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [svelte()],
  build: { target: 'safari15' },
  // Without the browser condition the tests would load Svelte's server build.
  resolve: process.env.VITEST ? { conditions: ['browser'] } : undefined,
  test: { environment: 'happy-dom' },
  // Tauri expects the dev server on this exact port.
  server: { port: 1420, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
})
