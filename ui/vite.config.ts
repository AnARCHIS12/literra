import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// Noms fixes : le moteur embarque ces trois fichiers à la compilation.
export default defineConfig({
  plugins: [vue()],
  build: {
    modulePreload: false,
    rollupOptions: { output: { entryFileNames: 'assets/app.js', assetFileNames: 'assets/app[extname]' } },
  },
})
