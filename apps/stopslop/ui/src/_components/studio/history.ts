import { useCallback, useState } from 'react';

import { loadError, useResource } from '@/store/app';

import type { Run } from './model';

// Changing the selection invalidates the previous result, including its actions.
export function useRead<T>(load: (key: number) => Promise<T>, key?: number, revision = 0) {
  const read = useCallback(() => load(key ?? 0), [load, key]);
  return useResource(read, revision, key !== undefined);
}

export function useRunAction(accept: (run: Run) => void) {
  const [busy, setBusy] = useState(false);
  const [error, fail] = useState('');

  async function submit(action: () => Promise<Run>) {
    setBusy(true);
    fail('');
    try {
      accept(await action());
    } catch (reason) {
      fail(loadError(reason));
    } finally {
      setBusy(false);
    }
  }

  return { busy, error, submit };
}
