import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

import { MAP, OPENAPI, PROBLEMS } from './src/api/routes.ts';

const target = 'http://localhost:4600';

const upstream = { target, changeOrigin: true };

export default defineConfig({
  resolve: { alias: { '@': decodeURIComponent(new URL('./src', import.meta.url).pathname) } },
  plugins: [react()],
  // A running tab must keep working when a new binary replaces the local server.
  build: { rolldownOptions: { output: { codeSplitting: false } } },
  server: {
    cors: false,
    proxy: {
      '/api/': {
        ...upstream,
        bypass(req) {
          if (req.method === 'GET' || req.method === 'HEAD') return;
          const { host, origin } = req.headers;
          const port = req.socket.localPort;
          const local = ['localhost', '127.0.0.1', '[::1]'].some(
            (name) => host === `${name}:${port}`,
          );
          // Reject before rewriting either header, including missing and opaque origins.
          if (!local || origin !== `http://${host}`) return false;
          req.headers.origin = target;
        },
      },
      [OPENAPI]: upstream,
      [MAP]: upstream,
      [PROBLEMS]: upstream,
    },
  },
});
