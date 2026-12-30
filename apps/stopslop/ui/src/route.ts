import {
  createContext,
  type MouseEvent,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import {
  createHashRouter,
  type Location,
  NavigationType,
  type RouteObject,
  useBlocker,
  useLocation,
  useMatch,
  useNavigate,
} from 'react-router';

export function clickedLink(event: MouseEvent) {
  const { defaultPrevented, button, metaKey, ctrlKey, shiftKey, altKey } = event;
  if (defaultPrevented || button !== 0 || metaKey || ctrlKey || shiftKey || altKey) return;
  if (event.target instanceof Element)
    return event.target.closest<HTMLAnchorElement>('a[href^="#/"]:not([target]):not([download])');
}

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

export const libraryId = 'resource-list';

export function useRoute() {
  const { location, hash } = useAddress();
  const section = useMatch('/:section/*')?.params.section;
  const legacy = hash && !hash.startsWith('#/');
  const raw = legacy ? hash.slice(1) : location.pathname.split('/').slice(2).join('/');
  // Both "tasks" and "runs" are valid workflow names under /workflows.
  if (!legacy && (section === 'tasks' || section === 'runs'))
    return {
      section: 'workflows',
      detail: section + '/' + decode(raw),
      session: session(location),
    };
  return { section: legacy ? 'layers' : section, detail: decode(raw), session: session(location) };
}

export function workflowView(target: string): 'task' | 'run' | 'workflow' {
  if (target.startsWith('tasks/')) return 'task';
  if (/^(?:runs\/|run:)/.test(target)) return 'run';
  return 'workflow';
}

function position() {
  return 'navigation' in window ? window.navigation.currentEntry?.index : undefined;
}

function entry() {
  const { history, location } = window;
  const state = { ...(history.state as object | null), idx: historyIndex() ?? 0 };
  return { state, url: location.href, position: position(), length: history.length };
}

// Register first, in the same phase as React Router, so it sees the new index
// and session key even when a native hash change clears history.state.
export function createAppRouter(routes: RouteObject[]) {
  const { history } = window;
  let previous = entry();
  const first = previous.state.idx;
  let last = first;
  let probe: 'back' | 'push' | 'replace' | undefined;

  function distance(event: PopStateEvent) {
    const next = position();
    if (previous.position !== undefined && next !== undefined) return next - previous.position;
    if (history.length !== previous.length) return 1;
    // With one forward entry, a push and a replacement can have the same length.
    // Only visit a predecessor known to belong to this app session.
    const { idx } = previous.state;
    if (!probe && idx + 1 === last && idx > first) {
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
    const { state, url } = previous;
    if (probe === 'back') {
      event.stopImmediatePropagation();
      probe = index === state.idx && window.location.href === url ? 'push' : 'replace';
      history.forward();
      return;
    }
    if (index !== undefined && (index !== state.idx || window.location.href === url)) return;
    const delta = distance(event);
    if (delta === undefined) return;
    // A native replacement has no entry to go back to. Replaying go(0) would reload.
    if (!delta) {
      event.stopImmediatePropagation();
      const hash = window.location.hash.slice(1);
      const target = hash && !hash.startsWith('/') ? '/layers/' + hash : hash;
      history.replaceState(state, '', url);
      void router.navigate(target || '/', { replace: true });
      return;
    }
    const idx = state.idx + delta;
    last = idx;
    history.replaceState({ idx, key: String(idx) }, '');
  }

  window.addEventListener('popstate', indexEntry);
  const router = createHashRouter(routes);
  let current = router.state.location;
  router.subscribe(({ location, historyAction }) => {
    // A blocked POP changes the address temporarily without committing a location.
    if (location === current) return;
    current = location;
    previous = entry();
    const { idx } = previous.state;
    last = historyAction === NavigationType.Push ? idx : Math.max(last, idx);
  });
  return router;
}

type DraftStatus = 'dirty' | 'saving' | null;

export function useNavigationGuard() {
  useLayoutEffect(() => {
    // History state can be cleared between router initialization and first mount.
    if (historyIndex() === undefined) window.history.replaceState(entry().state, '');
  }, []);
  const [active, setActive] = useState<DraftStatus>(null);
  const pending = useRef<DraftStatus>(null);
  const blocker = useBlocker(({ currentLocation, nextLocation, historyAction }) => {
    const selection =
      historyAction === NavigationType.Replace && nextLocation.state === session(currentLocation);
    if (selection || !active) return false;
    // A write may settle before React renders the blocked navigation.
    pending.current = active;
    return true;
  });

  // A dialog and the editor behind it share one blocker. Decide once, even
  // when a successful save unmounts the dialog before navigation resumes.
  useEffect(() => {
    if (!pending.current || blocker.state !== 'blocked') return;
    if (active === 'saving') {
      pending.current = 'saving';
      return;
    }
    const dirty = active === 'dirty';
    if (pending.current === 'saving' ? !dirty : canLeave(dirty)) blocker.proceed();
    else blocker.reset();
    pending.current = null;
  }, [active, blocker]);
  return { setActive, pending };
}

export const Navigation = createContext<ReturnType<typeof useNavigationGuard> | null>(null);

function canLeave(dirty: boolean) {
  return !dirty || window.confirm('Discard unsaved changes?');
}

function UnsavedChanges({ dirty, saving }: { dirty: boolean; saving: boolean }) {
  const setActive = useContext(Navigation)?.setActive;
  const enabled = dirty || saving;
  useLayoutEffect(() => {
    if (!enabled) return;
    setActive?.(saving ? 'saving' : 'dirty');
    const prevent = (event: BeforeUnloadEvent) => {
      event.preventDefault();
    };
    window.addEventListener('beforeunload', prevent);
    return () => {
      setActive?.(null);
      window.removeEventListener('beforeunload', prevent);
    };
  }, [setActive, enabled, saving]);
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
