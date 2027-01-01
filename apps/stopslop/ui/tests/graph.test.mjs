import assert from 'node:assert/strict';
import { test } from 'node:test';
import { act } from 'react';
import { setup, studio } from './studio.mjs';

const mount = await setup();
globalThis.SVGElement = window.SVGElement;
const vite = await studio();
const { EntityMap } = await vite.ssrLoadModule('/src/pages/design/network.tsx');

test('the full graph keeps its selected relationship and keyboard focus when its nodes move', async (t) => {
  const render = mount(t, EntityMap);
  t.mock.method(globalThis, 'ResizeObserver', function (measure) {
    this.observe = (node) => {
      Object.defineProperties(node, { clientWidth: { value: 970 }, clientHeight: { value: 650 } });
      measure();
    };
    this.disconnect = () => {};
  });
  const names = Array.from({ length: 100 }, (_, i) => 'File ' + i);
  const triple = { subject: 'File 0', predicate: 'imports', object: 'File 1' };
  const view = {
    graph_name: 'Dependencies',
    notes: [],
    stale: [],
    ontologies: {},
    terms: { edge: ['0', 'imports', '1'] },
    entity_ids: Object.fromEntries(names.map((name, i) => [name, String(i)])),
    graph: { assertions: { edge: { triple } }, containers: { Libraries: names.slice(0, 4) } },
  };
  async function show(order) {
    const entities = Object.fromEntries(order.map((name) => [name, { type: 'File' }]));
    await render({ view: { ...view, graph: { ...view.graph, entities } }, focus: 'edge' });
  }
  await show(names);
  const imported = document.querySelector('[data-key="1"] a.entity');
  assert.equal(document.querySelectorAll('a.entity').length, names.length);
  assert.equal(
    document.querySelector('svg a[aria-current]')?.getAttribute('href'),
    '#/graph/edge?graph=Dependencies',
  );
  await act(async () => imported.focus());
  assert.equal(document.querySelector('[data-key="0"] em')?.textContent, '← imports');
  await show(names.toReversed());
  assert.ok(document.activeElement === imported);
  assert.equal(document.querySelector('[data-key="0"] em')?.textContent, '← imports');
  assert.equal(
    document.querySelector('svg a[aria-current]')?.getAttribute('href'),
    '#/graph/edge?graph=Dependencies',
  );
  await act(async () => imported.blur());
  assert.equal(document.querySelector('[data-key="1"] em')?.textContent, '→ imports');
  assert.ok(!document.querySelector('[data-key="0"] em'));
});
