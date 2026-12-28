import { createContext, useContext, useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import {
  type Location,
  NavigationType,
  useBlocker,
  useLocation,
  useMatch,
  useNavigate,
  useNavigationType,
} from 'react-router';

function decode(value: string) {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

function session(location: Location) {
  return typeof location.state === 'string' ? location.state : location.key;
}

function historyIndex() {
  const index = (window.history.state as { idx?: unknown } | null)?.idx;
  return typeof index === 'number' && Number.isSafeInteger(index) ? index : undefined;
}

// A blocked traversal can show the rejected URL until the browser returns to this entry.
function useAddress() {
  const location = useLocation();
  return useMemo(
    () => ({ location, hash: window.location.hash, index: historyIndex() ?? 0 }),
    [location],
  );
}

export function useRoute() {
  const { location, hash } = useAddress();
  const section = useMatch('/:section/*')?.params.section;
  const legacy = hash && !hash.startsWith('#/');
  const raw = legacy ? hash.slice(1) : location.pathname.split('/').slice(2).join('/');
  return { section: legacy ? 'layers' : section, detail: decode(raw), session: session(location) };
}

function position() {
  return 'navigation' in window ? window.navigation.currentEntry?.index : undefined;
}

// The router survives editor remounts. Never probe before this page was loaded.
const firstEntry = typeof window === 'undefined' ? 0 : (historyIndex() ?? 0);

// Bare hash links create entries outside React Router. Give them a position before
// its popstate listener computes the distance to undo or replay a traversal.
function useHashEntries() {
  const location = useLocation();
  const navigate = useNavigate();
  const action = useNavigationType();
  const last = useRef(0);
  useLayoutEffect(() => {
    const { history } = window;
    // A native hash change can clear state after router initialization and
    // before this listener mounts. Restore the router's initial index.
    const index = historyIndex();
    const previous = { ...(history.state as object | null), idx: index ?? 0 };
    if (index === undefined) history.replaceState(previous, '');
    const url = window.location.href;
    const current = position();
    const length = history.length;
    last.current =
      action === NavigationType.Push ? previous.idx : Math.max(last.current, previous.idx);
    let probe: 'back' | 'push' | 'replace' | undefined;

    function distance(event: PopStateEvent) {
      const next = position();
      if (current !== undefined && next !== undefined) return next - current;
      if (history.length !== length) return 1;
      // With one forward entry, a push and a replacement can have the same length.
      // Only visit a predecessor known to belong to this app session.
      if (!probe && previous.idx + 1 === last.current && previous.idx > firstEntry) {
        event.stopImmediatePropagation();
        probe = 'back';
        history.back();
        return;
      }
      const pushed = probe === 'push';
      probe = undefined;
      return Number(pushed);
    }

    function indexEntry(event: PopStateEvent) {
      const index = historyIndex();
      if (probe === 'back') {
        event.stopImmediatePropagation();
        probe = index === previous.idx && window.location.href === url ? 'push' : 'replace';
        history.forward();
        return;
      }
      if (typeof index === 'number' && (index !== previous.idx || window.location.href === url))
        return;
      const delta = distance(event);
      if (delta === undefined) return;
      // A native replacement has no entry to go back to. Replaying go(0) would reload.
      if (!delta) {
        event.stopImmediatePropagation();
        const hash = window.location.hash.slice(1);
        const target = hash && !hash.startsWith('/') ? '/layers/' + hash : hash;
        history.replaceState(previous, '', url);
        void navigate(target || '/', { replace: true });
        return;
      }
      const idx = previous.idx + delta;
      last.current = idx;
      history.replaceState({ idx, key: String(idx) }, '');
    }

    window.addEventListener('popstate', indexEntry, true);
    return () => {
      window.removeEventListener('popstate', indexEntry, true);
    };
  }, [location, navigate, action]);
}

type DraftStatus = 'dirty' | 'saving' | null;

export function useNavigationGuard() {
  useHashEntries();
  const active = useRef<DraftStatus>(null);
  const pending = useRef<DraftStatus>(null);
  const blocker = useBlocker(({ currentLocation, nextLocation, historyAction }) => {
    const selection =
      historyAction === NavigationType.Replace && nextLocation.state === session(currentLocation);
    if (selection || !active.current) return false;
    // A write may settle before React renders the blocked navigation.
    pending.current = active.current;
    return true;
  });
  return { active, pending, blocker };
}

export const Navigation = createContext<ReturnType<typeof useNavigationGuard> | null>(null);

function canLeave(dirty: boolean) {
  return !dirty || window.confirm('Discard unsaved changes?');
}

function UnsavedChanges({ dirty, saving }: { dirty: boolean; saving: boolean }) {
  const { active, pending, blocker } = useContext(Navigation) ?? {};
  const enabled = dirty || saving;
  useLayoutEffect(() => {
    if (!enabled) return;
    if (active) active.current = saving ? 'saving' : 'dirty';
    const prevent = (event: BeforeUnloadEvent) => {
      event.preventDefault();
    };
    window.addEventListener('beforeunload', prevent);
    return () => {
      if (active) active.current = null;
      window.removeEventListener('beforeunload', prevent);
    };
  }, [active, enabled, saving]);

  useEffect(() => {
    if (!pending || blocker?.state !== 'blocked') return;
    if (saving) {
      pending.current = 'saving';
      return;
    }
    if (pending.current === 'saving' ? !dirty : canLeave(dirty)) blocker.proceed();
    else blocker.reset();
    pending.current = null;
  }, [blocker, dirty, saving, pending]);
  return null;
}

export const draftGuard = { canLeave, UnsavedChanges };

// Keep the editor mounted when it updates its own selection.
export function useReplace() {
  const navigate = useNavigate();
  const { location, hash, index } = useAddress();
  const pending = useContext(Navigation)?.pending;
  const current = useRef<{ location: Location; select: (path: string) => void } | null>(null);
  useLayoutEffect(() => {
    let target: string | undefined;
    let leaving = false;

    function flush() {
      if (!target || window.location.hash !== hash || (historyIndex() ?? 0) !== index) return;
      if (leaving) {
        // A successful save can finish while the router is replaying a blocked
        // traversal. Update the departing entry without starting another navigation.
        window.history.replaceState(window.history.state, '', '#' + target);
      } else if (pending?.current) return;
      else void navigate(target, { replace: true, state: session(location) });
      target = undefined;
    }

    current.current = {
      location,
      select(path) {
        leaving = pending?.current === 'saving';
        target = path === location.pathname + location.search ? undefined : path;
        flush();
      },
    };
    // Cancel can finish before the browser restores the editor's history entry.
    window.addEventListener('popstate', flush);
    return () => {
      current.current = null;
      window.removeEventListener('popstate', flush);
    };
  }, [location, hash, index, navigate, pending]);
  return (path: string) => {
    if (current.current?.location === location) current.current.select(path);
  };
}
