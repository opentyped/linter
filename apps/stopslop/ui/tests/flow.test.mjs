import assert from 'node:assert/strict';
import { test } from 'node:test';
import { runnerImport } from 'vite';

const {
  module: { arrange },
} = await runnerImport('./src/pages/flows/layout.ts');

test('a long route can rejoin at the last decision and return to the start', () => {
  const count = 12_000;
  const steps = {
    start: { exit: { branch: { yes: 'step0', no: 'retry' } } },
    retry: { exit: { branch: { yes: 'start', no: 'done' } } },
    done: { exit: { end: 'ok' } },
  };
  for (let i = 0; i < count; i++) {
    steps['step' + i] = { exit: { next: i + 1 === count ? 'retry' : 'step' + (i + 1) } };
  }
  const { nodes } = arrange({ start: 'start', steps }, { width: 900, height: 600 });
  const start = nodes[0];
  const retry = nodes.at(-2);
  assert.equal(nodes.length, count + 3);
  assert.equal(retry.rank, count + 1);
  assert.equal(start.exits[1].to.id, 'retry');
  assert.equal(start.exits[1].loop, false);
  assert.equal(retry.exits[0].to.id, 'start');
  assert.equal(retry.exits[0].loop, true);
  assert.equal(start.left, retry.left);
});

test('a folded route keeps the decision, retry and success together', () => {
  const steps = {
    open: { exit: { next: 'prepare' } },
    prepare: { exit: { next: 'pay' } },
    pay: { exit: { branch: { yes: 'retry', no: 'record' } } },
    retry: { exit: { next: 'pay' } },
    record: { exit: { next: 'ship' } },
    ship: { exit: { next: 'receipt' } },
    receipt: { exit: { next: 'close' } },
    close: { exit: { end: 'ok' } },
  };
  const flow = { start: 'open', steps };
  const { nodes } = arrange(flow, { width: 1520, height: 485 });
  const columns = Map.groupBy(nodes, (node) => node.left);
  assert.deepEqual(
    Array.from(columns.values(), (group) => group.map((node) => node.id)),
    [
      ['open', 'prepare'],
      ['pay', 'retry', 'record', 'ship'],
      ['receipt', 'close'],
    ],
  );
  assert.equal(nodes[3].y, nodes[4].y);
  const tall = arrange(flow, { width: 450, height: 1200 });
  assert.equal(new Set(tall.nodes.map((node) => node.left)).size, 1);
});
