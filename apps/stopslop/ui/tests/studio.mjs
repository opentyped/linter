import { after } from 'node:test';
import { createServer } from 'vite';

// Keep Vite alive for lazy Markdown imports. Canvas interactions use real React Flow in instructions.test.mjs.
export async function studio() {
  const server = await createServer({
    configFile: false,
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    resolve: { alias: { '@': process.cwd() + '/src' } },
    plugins: [
      {
        name: 'omit-workflow-canvas',
        transform(_, id) {
          if (id.endsWith('/studio/graph.tsx')) return 'export function Graph() { return null; }';
        },
      },
    ],
  });
  after(() => server.close());
  return server;
}
