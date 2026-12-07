import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
export default defineConfig({
  plugins: [react()],
  server: { port: 5173, strictPort: true, proxy: { '/api': 'http://127.0.0.1:8081' } },
  // Bibliothèques stables dans leurs propres fichiers : le navigateur les garde en cache d’une version du jeu à l’autre.
  build: { rollupOptions: { output: { manualChunks: { maplibre: ['maplibre-gl'], react: ['react', 'react-dom'], icons: ['lucide-react'] } } } },
});
