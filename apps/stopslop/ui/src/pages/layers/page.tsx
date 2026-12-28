import styled from '@emotion/styled';
import Alert from '@mui/material/Alert';
import { useTheme } from '@mui/material/styles';
import { useMemo, useState } from 'react';

import { useRecheck } from '@/_components/finding';
import { Loading, progress } from '@/_components/loading';
import { PartialChecks } from '@/_components/report';
import { Status } from '@/_components/status';
import type { File, Problem, Repo } from '@/api';
import type { Neighbor } from '@/api/neighbor';
import { useReplace } from '@/route';
import type { Resource } from '@/store/app';
import { hues, theme } from '@/theme';

import { Canvas } from './_components/map/canvas';
import type { Picked } from './_components/map/draw';
import { arrange, type Layout } from './_components/map/layout';
import { Legend } from './_components/map/legend';
import { MapToolbar } from './_components/map/toolbar';
import { type Grouping, home } from './_components/map/tree';
import { Inside } from './_components/panel/box';
import { Clusters } from './_components/panel/cluster';
import { About } from './_components/panel/file';
import { Layers } from './_components/panel/layer';
import { Problems } from './_components/panel/problem';
import { Pulls } from './_components/panel/pull';
import { Search } from './_components/panel/search';

const Visual = styled.div`
  height: 100%;
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  .swatch {
    display: inline-block;
    flex: none;
    width: 12px;
    height: 12px;
    border-radius: 3px;
  }
  button,
  input {
    padding: 4px 10px;
    border: 1px solid var(--edge);
    border-radius: 6px;
    background: var(--surface);
    color: inherit;
    font: inherit;
  }
  button {
    cursor: pointer;
  }
  & :focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
`;

const MapLayout = styled.main`
  display: grid;
  grid-template-columns: 1fr 380px;
  min-height: 0;
  .stage,
  .map {
    position: relative;
    min-width: 0;
    height: 100%;
    overflow: hidden;
  }
  .map canvas {
    display: block;
    width: 100%;
    height: 100%;
    touch-action: none;
    cursor: grab;
    &.over {
      cursor: pointer;
    }
    &:active {
      cursor: grabbing;
    }
  }
  .tip {
    position: absolute;
    pointer-events: none;
    width: max-content;
    max-width: min(420px, 100%);
    overflow-wrap: anywhere;
    z-index: 1;
    padding: 5px 8px;
    border: 1px solid var(--edge);
    border-radius: 6px;
    background: var(--surface);
    white-space: pre-line;
  }

  @media (max-width: 980px) {
    grid-template-columns: minmax(0, 1fr) 290px;
  }
  @media (max-width: 740px) {
    grid-template-columns: 100%;
    grid-template-rows: 55% 45%;
  }
`;

const Details = styled.aside`
  overflow: auto;
  display: flex;
  flex-direction: column;
  min-height: 0;
  border-left: 1px solid var(--line);
  background: var(--surface);
  h2 {
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  h3 {
    margin-top: 12px;
    color: var(--soft);
    font-size: 12px;
    font-weight: 500;
  }
  h3 .swatch {
    height: 3px;
    margin-right: 6px;
    vertical-align: middle;
  }
  section {
    padding: 14px 16px;
  }
  section + section {
    border-top: 1px solid var(--line);
  }
  .fill {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 160px;
  }
  .fill .list {
    flex: 1;
    max-height: none;
    margin-top: 8px;
  }
  .list,
  .rows {
    max-height: 210px;
    overflow: auto;
  }
  .rows {
    padding: 0;
    list-style: none;
  }
  .layers {
    max-height: none;
  }
  .list p,
  .rows p {
    color: var(--soft);
  }
  .title {
    display: flex;
    justify-content: space-between;
    align-items: start;
    gap: 8px;
  }
  .list ul {
    position: relative;
    padding: 0;
    list-style: none;
  }
  .list li {
    position: absolute;
    width: 100%;
  }
  .list button,
  .rows button {
    width: 100%;
    margin-left: -4px;
    padding: 2px 4px;
    border: 0;
    border-radius: 4px;
    background: none;
    overflow-wrap: anywhere;
    text-align: left;
  }
  .list button:hover,
  .rows button:hover {
    background: var(--plane);
  }
  .problem {
    padding: 8px 0;
    border-top: 1px solid var(--line);
    overflow-wrap: anywhere;
  }
  .problem p {
    color: var(--soft);
  }
  .wrong {
    padding: 24px;
    white-space: pre-wrap;
  }
  .against::before {
    color: var(--critical);
    content: '▲ ';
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
  const box = file ? null : (layout.boxes.find((box) => box.key === address) ?? null);
  return { file, box, missing: !!address && address !== 'clusters' && !file && !box };
}

export function Look({
  repo,
  problems,
  skipped,
  onReload,
  address,
  problemError,
  refreshing,
}: LookProps) {
  const { page, recheck } = useRecheck(onReload);
  const [by, setBy] = useState<Grouping>(address === 'clusters' ? 'cluster' : 'package');
  const [hidden, setHidden] = useState<ReadonlySet<string>>(new Set());
  const replace = useReplace();
  const [query, setQuery] = useState('');
  const dark = useTheme().palette.mode === 'dark';

  const colors = useMemo(() => hues(repo), [repo]);
  // The colors are the page's, which change with `dark`.
  const palette = useMemo(() => ({ dark, ...theme(colors) }), [colors, dark]);
  const layout = useMemo(() => arrange(repo, by, hidden), [repo, by, hidden]);
  const wrong = useMemo(() => new Set(problems?.map((problem) => problem.path)), [problems]);

  const { file, box, missing } = resolveSelection(repo, layout, address);
  const select = (to: string) => {
    setQuery('');
    replace(`/layers/${encodeURIComponent(to)}`);
  };
  const pick = ({ file, box }: Picked) => {
    select(file?.path ?? box?.key ?? '');
  };
  const open = (file: File | null) => {
    select(file?.path ?? '');
  };
  return (
    <Visual ref={page} className="visual">
      <MapToolbar
        {...{ repo, problems, by, query, onReload }}
        checkNote={<PartialChecks skipped={skipped} />}
        onBy={setBy}
        onQuery={setQuery}
      />
      <MapLayout>
        <div className="stage">
          <Canvas {...{ layout, wrong }} theme={palette} picked={{ file, box }} onPick={pick} />
          <Legend hues={colors} hidden={hidden} onHidden={setHidden} />
        </div>
        <Details>
          {missing && !query && (
            <Alert severity="warning">
              This file or layer is unavailable. <a href="#/layers">Show all layers</a>
            </Alert>
          )}
          <CheckStatus
            error={problemError}
            refreshing={refreshing}
            checking={!!query && !problems}
          />
          {query ? (
            <Search repo={repo} query={query} onSelect={open} />
          ) : (
            <Beside
              {...{ repo, layout, problems, skipped, by, file, box }}
              showProblems={!problemError && !refreshing}
              recheck={recheck}
              onSelect={select}
            />
          )}
        </Details>
      </MapLayout>
    </Visual>
  );
}

type BesideProps = Picked & {
  skipped: string[];
  repo: Repo;
  layout: Layout;
  problems: Problem[] | null;
  showProblems: boolean;
  recheck: () => void;
  by: Grouping;
  onSelect: (to: string) => void;
};

/**
 * The map in words, or what is looked at; then what is wrong there, and the files other packages
 * pull on.
 */
function Beside({
  repo,
  layout,
  problems,
  skipped,
  showProblems,
  recheck,
  by,
  file,
  box,
  onSelect,
}: BesideProps) {
  const open = (file: File | null) => {
    onSelect(file?.path ?? '');
  };
  const files = file ? [file] : (box?.files ?? null);
  // A package has a box of its own, or one in each cluster its files are in.
  const openPackage = (neighbor: Neighbor) => {
    const found = home(layout.boxes, neighbor.files);
    if (found) onSelect(found.key);
  };
  return (
    <>
      {file ? (
        <About file={file} onSelect={open} />
      ) : box ? (
        <Inside box={box} onSelect={open} onNeighbor={openPackage} />
      ) : by === 'package' ? (
        <Layers {...{ layout, onSelect }} />
      ) : (
        <Clusters repo={repo} onSelect={open} />
      )}
      {showProblems && <Problems {...{ skipped, problems, files, onSelect, recheck }} />}
      <Pulls repo={repo} files={files} onSelect={open} />
    </>
  );
}
