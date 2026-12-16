import {defineConfig} from 'vite'
import vue from '@vitejs/plugin-vue'
export default defineConfig({
  plugins:[vue()],
  build:{
    rollupOptions:{
      input:{
        main:'index.html',
        preview:'preview.html',
        ext:'ext.html',
      },
    },
  },
  server:{watch:{ignored:['**/src-tauri/**','**/docs/_rea_work/**']}},
})
