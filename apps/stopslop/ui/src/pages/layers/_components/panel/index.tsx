import Alert from '@mui/material/Alert';
import type { ReactNode } from 'react';

import type { Problem, Repo } from '@/api';

import type { Picked } from '../map/draw';
import type { Layout } from '../map/layout';
import type { Unit, View } from '../map/units';
import { Inside } from './box';
import { Clusters } from './cluster';
import { About } from './file';
import { type Actions, Head } from './head';
import { Layers } from './layer';
import { Problems } from './problem';
import { Pulls } from './pull';
import { type matches, Search } from './search';
import { Details } from './styles';
import { UnitDetails } from './unit';

export type Panel = 'issues' | 'browse' | null;

type InspectorProps = Picked &
  Actions & {
    address: string;
    repo: Repo;
    problems: Problem[] | null;
    status: ReactNode;
    hidden: ReadonlySet<string>;
    skipped: string[];
    missing: boolean;
    layout?: Layout;
    unit?: Unit;
    recheck: () => void;
    panel: Panel;
    by: View;
    query: string;
    results: ReturnType<typeof matches>;
  };

function heading({ query, panel, file, box, address, unit }: InspectorProps) {
  if (query) return 'Search results';
  if (panel === 'issues') return 'Project issues';
  if (panel === 'browse') return 'Browse map';
  if (address.startsWith('/') && !unit) return 'Unavailable unit';
  return unit?.label ?? file?.path ?? box?.name ?? address;
}

function parentOf({ file, box, layout }: Picked & { layout: Layout }) {
  const first = file ?? box?.files[0];
  const chain = first && layout.chains.get(first);
  if (!chain) return;
  const parent = file ? chain.at(-1) : chain[chain.findIndex((b) => b === box) - 1];
  if (parent?.depth && parent.key !== file?.path) return parent;
}

export function Inspector(props: InspectorProps) {
  const { query, results, panel, layout, by, repo, onSelect, address, unit } = props;
  const { file, box } = query || panel ? { file: null, box: null } : props;
  const parent = layout && parentOf({ file, box, layout });
  const title = heading(props);
  return (
    <Details aria-label={title}>
      <Head {...props} {...{ file, box, title, parent }} searching={!!query} />
      <div className="content" key={query ? 'search' : (panel ?? address)}>
        {query ? (
          <Search {...{ results, onSelect }} />
        ) : panel === 'browse' && layout ? (
          <>
            <Layers {...{ layout, onSelect }} />
            {by === 'cluster' && <Clusters {...{ repo, onSelect }} />}
            <Pulls repo={repo} files={null} onSelect={onSelect} />
          </>
        ) : unit && !panel ? (
          <UnitDetails {...{ repo, unit, onSelect }} hidden={props.hidden} />
        ) : (
          <Selection {...props} {...{ file, box }} />
        )}
      </div>
    </Details>
  );
}

function Selection(props: InspectorProps) {
  const { file, box, repo, panel, address, layout, onSelect, problems, skipped, recheck } = props;
  const files = file ? [file] : (box?.files ?? []);
  return (
    <>
      <Notice {...props} />
      {panel === 'issues' && props.status}
      {problems && (
        <Problems
          {...{ skipped, problems, onSelect, recheck }}
          path={address}
          files={panel === 'issues' ? null : files}
        />
      )}
      {file && <About {...{ file, onSelect }} />}
      {box && layout && <Inside {...{ box, onSelect }} tree={layout} />}
      {(file ?? box) && <Pulls {...{ repo, files, onSelect }} />}
    </>
  );
}

function Notice({ panel, missing, file, layout, by, onSelect }: InspectorProps) {
  return (
    <>
      {!panel && missing && (
        <Alert severity="warning">
          This file or layer is unavailable.{' '}
          <a href={by === 'levels' ? '#/layers' : '#/layers?by=package'}>Back to map</a>
        </Alert>
      )}
      {file && layout && !layout.cells.has(file) && (
        <section>
          {file.test ? (
            <p>The map excludes test files.</p>
          ) : by === 'cluster' && file.cluster === null ? (
            <p>This file has no cluster. Switch to Packages to see it on the map.</p>
          ) : (
            <p>
              This layer is hidden.{' '}
              <button
                className="reveal"
                onClick={() => {
                  onSelect(file.path);
                }}
              >
                Show layer
              </button>
            </p>
          )}
        </section>
      )}
    </>
  );
}
