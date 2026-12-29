import styled from '@emotion/styled';
import Button from '@mui/material/Button';
import { useTheme } from '@mui/material/styles';
import { useMemo, useRef, useState } from 'react';
import { useLocation } from 'react-router';

import { useRecheck } from '@/_components/finding';
import { Loading, progress } from '@/_components/loading';
import { PartialChecks } from '@/_components/report';
import { Status } from '@/_components/status';
import type { Problem, Repo } from '@/api';
import { layerLink } from '@/api/routes';
import { useReplace } from '@/route';
import type { Resource } from '@/store/app';
import { theme } from '@/theme';

import { Canvas } from './_components/map/canvas';
import type { Picked } from './_components/map/draw';
import { arrange, type Layout, type Size } from './_components/map/layout';
import { Levels } from './_components/map/levels';
import { MapToolbar } from './_components/map/toolbar';
import type { Box } from './_components/map/tree';
import { useFilters, type View } from './_components/map/units';
import { Inspector, type Panel } from './_components/panel';
import { matches, searchKey } from './_components/panel/search';

const Visual = styled.div`
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 340px;
  min-width: 0;
  container-type: inline-size;
  & :focus-visible:not(input) {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
  & > header {
    flex: none;
  }
`;

const MapLayout = styled.main`
  display: grid;
  flex: 1;
  grid-template-rows: minmax(0, 1fr);
  grid-template-columns: minmax(0, 1fr) auto;
  min-height: 0;
  @media (max-width: 800px) {
    grid-template-columns: minmax(0, 1fr);
    &[data-open='true'] {
      grid-template-rows: minmax(0, 45%) minmax(0, 55%);
    }
  }
`;

type LookProps = {
  address: string;
  skipped: string[];
  problemError?: string;
  refreshing?: boolean;
  repo: Repo;
  problems: Problem[] | null;
  onReload: () => void;
};

type PageProps = Omit<LookProps, 'repo' | 'refreshing'> & { map: Resource<Repo> };

// Only retain a map on an explicit refresh in this route session. Newly read
// findings belong to the replacement map, never to the previous one.
export function LayersPage({ map, onReload, problems, problemError, ...props }: PageProps) {
  const [previous, keep] = useState<Repo>();
  if (map.data && previous) keep(undefined);
  const repo = map.data ?? previous;
  const error = [map.error, problemError].filter(Boolean).join(' ') || undefined;
  if (!repo) return <Status label="Loading layers…" error={error} retry={onReload} />;

  function refresh() {
    keep(repo);
    onReload();
  }

  return (
    <Look
      {...props}
      repo={repo}
      onReload={refresh}
      refreshing={!map.data && !error}
      problemError={error && !map.data ? `${error} Showing the previous map.` : error}
      problems={map.data ? problems : null}
    />
  );
}

function CheckStatus({
  error,
  refreshing,
  checking,
}: {
  error?: string;
  refreshing?: boolean;
  checking: boolean;
}) {
  if (error) return <Status error={error} />;
  if (refreshing) return <Loading label="Refreshing layers…" inline />;
  return checking ? <Loading label={progress.issues} inline /> : null;
}

function resolveSelection(repo: Repo, layout: Layout, address: string) {
  const file = repo.byPath.get(address) ?? null;
  const find = (box: Box) => {
    if (box.key === address) return true;
    // Older links identify a package within its cluster by the package at its centre.
    if (!address.startsWith('around ')) return false;
    const first = box.files[0];
    const name = repo.clusters[first?.cluster ?? -1];
    return !!first && box.depth === 2 && address === `around ${name ?? ''} ${first.home}`;
  };
  const box = file ? null : (layout.boxes.find(find) ?? null);
  const missing = !!address && address !== 'clusters' && !file && !box;
  return { file, box, missing };
}

type Visit = { address: string; panel: Panel; by: View };

function view(repo: Repo, address: string, search: string): View {
  const mode = new URLSearchParams(search).get('by');
  if (mode === 'levels' || mode === 'cluster') return mode;
  if (!repo.byPath.has(address) && /^(clusters$|cluster \d+|around )/.test(address))
    return 'cluster';
  return address || mode === 'package' ? 'package' : 'levels';
}

function useAddress(repo: Repo, address: string) {
  const { search } = useLocation();
  const replace = useReplace();
  const by = view(repo, address, search);

  function navigate(to: string, mode = by) {
    const path = to || (mode === 'cluster' ? 'clusters' : '');
    const url = path ? layerLink(path).slice(1) : '/layers';
    replace(view(repo, path, '') === mode ? url : `${url}?by=${mode}`);
  }

  return { by, navigate };
}

function useReturnFocus() {
  const input = useRef<HTMLInputElement>(null);
  const trigger = useRef<HTMLElement>(null);

  function remember() {
    const active = document.activeElement;
    if (active instanceof HTMLElement && active !== document.body && !active.closest('aside')) {
      trigger.current = active;
    }
  }

  function restore() {
    const target = trigger.current?.isConnected ? trigger.current : input.current;
    target?.focus({ preventScroll: true });
    trigger.current = null;
  }

  return { input, remember, restore };
}

function useSelection({ repo, address }: LookProps) {
  const { by, navigate } = useAddress(repo, address);
  const { input, remember, restore } = useReturnFocus();
  const filters = useFilters(repo, by);
  const [query, onQuery] = useState('');
  const [panel, setPanel] = useState<Panel>(null);
  const [trail, setTrail] = useState<Visit[]>([]);

  function go(to: string, mode = by) {
    onQuery('');
    navigate(to, mode);
  }

  function close() {
    setPanel(null);
    setTrail([]);
    go('');
    restore();
  }

  function onSelect(to: string, mode: View = by === 'levels' ? 'package' : by) {
    if (!to) {
      close();
      return;
    }
    remember();
    if (panel || (address && address !== 'clusters' && (address !== to || by !== mode))) {
      setTrail([...trail, { address, panel, by }]);
    }
    filters.reveal(to, mode);
    setPanel(null);
    go(to, mode);
  }

  function back() {
    const visit = trail.at(-1);
    if (!visit) return;
    setTrail(trail.slice(0, -1));
    setPanel(visit.panel);
    go(visit.address, visit.by);
  }

  function toggle(next: Panel) {
    remember();
    onQuery('');
    setPanel(panel === next ? null : next);
  }

  function onBy(next: View) {
    if (by === next) return;
    if (next === 'levels' && panel === 'browse') setPanel(null);
    setTrail([]);
    const selected = next === 'levels' ? filters.find(address) : repo.byPath.get(address);
    if (selected && next === 'levels') filters.reveal(address, next);
    navigate(selected ? address : '', next);
  }

  function onHidden(next: ReadonlySet<string>) {
    filters.setHidden(next);
    setTrail([]);
  }

  const dismiss = () => {
    if (query) {
      onQuery('');
      input.current?.focus();
    } else close();
  };
  const actions = {
    onClose: dismiss,
    onSelect,
    onBack: trail.length && !panel && !query ? back : undefined,
  };
  return { ...filters, by, onBy, query, onQuery, onHidden, input, actions, panel, toggle };
}

function useMap(props: LookProps, state: ReturnType<typeof useSelection>) {
  const { repo, address, problems } = props;
  const { by, hidden, query, visible, colors } = state;
  const [size, setSize] = useState<Size>();
  const dark = useTheme().palette.mode === 'dark';
  const palette = useMemo(
    () => (by === 'levels' ? null : { dark, ...theme(colors) }),
    [by, colors, dark],
  );
  const layout = useMemo(
    () => (by === 'levels' ? undefined : arrange(repo, by, hidden, size)),
    [repo, by, hidden, size],
  );
  const unit = by === 'levels' ? state.find(address) : undefined;
  const selection = layout
    ? resolveSelection(repo, layout, address)
    : { file: null, box: null, missing: !!address && !unit };
  const wrong = useMemo(() => new Set(problems?.map((problem) => problem.path)), [problems]);
  const results = useMemo(
    () => matches(repo, layout?.boxes ?? [], query, visible),
    [repo, layout, query, visible],
  );
  const filters = {
    hues: colors,
    hidden,
    onHidden(next: ReadonlySet<string>) {
      state.onHidden(next);
      if (
        (unit && next.has(unit.layer)) ||
        selection.box?.files.every((file) => next.has(file.layer))
      )
        state.actions.onSelect('');
    },
  };
  return { filters, layout, visible, unit, selection, results, palette, wrong, setSize };
}

export function Look(props: LookProps) {
  const { repo, problems, skipped, onReload, problemError, refreshing } = props;
  const { page, recheck } = useRecheck(onReload);
  const state = useSelection(props);
  const { by, onBy, hidden, onHidden, input, query, onQuery, actions, panel, toggle } = state;
  const { filters, layout, visible, unit, selection, results, palette, wrong, setSize } = useMap(
    props,
    state,
  );
  const open = !!query || !!(panel ?? unit ?? selection.file ?? selection.box ?? selection.missing);
  const pick = ({ file, box }: Picked) => {
    actions.onSelect(file?.path ?? box?.key ?? '');
  };
  const empty = <Empty {...{ hidden, onHidden, by, onBy }} />;
  return (
    <Visual
      ref={page}
      className="visual"
      onKeyDown={(event) => {
        if (!open || event.defaultPrevented || !event.currentTarget.contains(event.target as Node))
          return;
        if (event.key === 'Escape') {
          event.preventDefault();
          actions.onClose();
        } else if (query) searchKey(event, input.current);
      }}
    >
      <MapToolbar
        {...{ repo, problems, by, query, onReload, input, onBy, onQuery, filters, visible }}
        checkNote={<PartialChecks skipped={skipped} />}
        onEnter={() => {
          if (results[0]) actions.onSelect(results[0].key, results[0].view);
        }}
        issues={!query && panel === 'issues'}
        onIssues={() => {
          toggle('issues');
        }}
      />
      <CheckStatus error={problemError} refreshing={refreshing} checking={!problems} />
      <MapLayout data-open={open}>
        {layout && palette ? (
          <Canvas
            {...{ layout, wrong }}
            theme={palette}
            picked={selection}
            onPick={pick}
            onSize={setSize}
            browsing={!query && panel === 'browse'}
            onBrowse={() => {
              toggle('browse');
            }}
          >
            {empty}
          </Canvas>
        ) : (
          <Levels {...{ visible, unit }} colors={filters.hues} onSelect={actions.onSelect}>
            {empty}
          </Levels>
        )}
        {open && (
          <Inspector
            {...props}
            {...actions}
            {...selection}
            {...{ layout, results, query, by, panel, recheck, unit }}
          />
        )}
      </MapLayout>
    </Visual>
  );
}

function Empty({
  hidden,
  onHidden,
  by,
  onBy,
}: Pick<ReturnType<typeof useSelection>, 'hidden' | 'onHidden' | 'by' | 'onBy'>) {
  if (hidden.size)
    return (
      <>
        No files in the visible layers.
        <Button
          onClick={() => {
            onHidden(new Set());
          }}
        >
          Show all layers
        </Button>
      </>
    );
  if (by !== 'package')
    return (
      <>
        {by === 'levels'
          ? 'No dependency levels to display.'
          : 'No clusters found among source files.'}
        <Button
          onClick={() => {
            onBy('package');
          }}
        >
          Show packages
        </Button>
      </>
    );
  return <>No source files to display.</>;
}
