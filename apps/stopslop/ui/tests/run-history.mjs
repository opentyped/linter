import { runnerImport } from 'vite';
import { api } from './studio.mjs';

export async function mountHistory(t, renderComponent, id, respond) {
  api(t, respond);
  const {
    module: { Runs },
  } = await runnerImport('./src/_components/studio/runs.tsx', {
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  const select = t.mock.fn();
  const onProjectChange = t.mock.fn();
  await renderComponent(t, Runs)({ id, select, onProjectChange });
  return { select, onProjectChange };
}
