import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
export default defineConfig({
  plugins: [react()],
  // Moteur natif sur 8081 par défaut ; GAMEGPT_API=http://127.0.0.1:8090 pour utiliser celui du jeu Docker.
  server: { port: 5173, strictPort: true, proxy: { '/api': process.env.GAMEGPT_API || 'http://127.0.0.1:8081' } },
  // Bibliothèques stables dans leurs propres fichiers : le navigateur les garde en cache d’une version du jeu à l’autre.
  build: { rollupOptions: { output: { manualChunks: { maplibre: ['maplibre-gl'], react: ['react', 'react-dom'], icons: ['lucide-react'] } } } },
});
