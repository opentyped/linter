import { useMemo, useState } from 'react';

import type { File, Repo } from '@/api';
import { hues } from '@/theme';

import type { Grouping } from './tree';

export type View = 'levels' | Grouping;

export const direction = { usedBy: '← Used by', uses: '→ Uses' };

export type Unit = Omit<Repo['levels'][number], 'files' | 'uses'> & {
  key: string;
  label: string;
  files: File[];
  uses: Unit[];
  usedBy: Unit[];
};

export function pathPrefix(paths: string[]) {
  if (paths.length < 2) return '';
  let folder = '';
  for (const part of (paths[0] ?? '').split('/').slice(0, -1)) {
    const next = folder + part + '/';
    if (!paths.every((path) => path.startsWith(next))) break;
    folder = next;
  }
  return folder;
}

// Qualify repeated names before filtering so a unit keeps its label throughout a trace.
function distinguish(all: Unit[]) {
  for (const group of Map.groupBy(all, (unit) => unit.name).values()) {
    if (group.length === 1) continue;
    const root = pathPrefix(group.map((unit) => unit.key));
    const paths = group.map((unit) => unit.key.slice(root.length));
    const parts = paths.map((path) => path.split('/')[0]);
    const labels = new Set(parts).size === group.length ? parts : paths;
    for (const [index, unit] of group.entries()) {
      unit.label = `${unit.name} · ${labels[index] ?? unit.key}`;
    }
  }
}

// Resolve the server's indices before sorting. A source path, unlike an index,
// can also identify the unit after refresh and open the same file on the map.
function units({ levels, files }: Repo) {
  if (!Array.isArray(levels)) return [];
  const all = levels.map<Unit>((level) => {
    const members = level.files.flatMap((index) => files[index] ?? []);
    const key = members[0]?.path ?? `${level.layer} / ${level.name}`;
    const layer = level.layer || 'Unassigned';
    return { ...level, key, label: level.name, layer, files: members, uses: [], usedBy: [] };
  });
  distinguish(all);
  for (const [index, unit] of all.entries()) {
    for (const target of levels[index]?.uses ?? []) {
      const other = all[target];
      if (!other) continue;
      unit.uses.push(other);
      other.usedBy.push(unit);
    }
  }
  return all.sort((a, b) => b.rank - a.rank);
}

const tones = new Map([
  ['entrypoint', '--layer-0'],
  ['domain', '--layer-6'],
  ['external', '--layer-1'],
  ['std', '--layer-2'],
]);

// A unit can span several inner file layers. Keep the two treemaps' filter
// together, and filter Levels by the addresses actually present on its rows.
export function useFilters(repo: Repo, by: View) {
  const maps = useState<ReadonlySet<string>>(new Set());
  const levels = useState<ReadonlySet<string>>(new Set());
  const showing = by === 'levels';
  const [hidden, setHidden] = showing ? levels : maps;
  const all = useMemo(() => units(repo), [repo]);
  const colors = useMemo(() => {
    if (!showing) return hues(repo);
    return new Map(all.map(({ layer, level }) => [layer, tones.get(level) ?? '--layer-other']));
  }, [showing, repo, all]);
  const visible = useMemo(
    () => (showing ? all.filter((unit) => !hidden.has(unit.layer)) : []),
    [all, hidden, showing],
  );

  function find(path: string) {
    if (!path) return;
    return all.find((unit) => unit.key === path || unit.files.some((file) => file.path === path));
  }

  function reveal(path: string, mode: View) {
    const [filtered, update] = mode === 'levels' ? levels : maps;
    const target = mode === 'levels' ? find(path) : repo.byPath.get(path);
    if (target && filtered.has(target.layer)) update(filtered.difference(new Set([target.layer])));
  }

  return { hidden, setHidden, colors, visible, find, reveal };
}

export function flow(from: Unit, to: Unit) {
  if (from.rank === to.rank && from.level === to.level) return 'Cycle';
  if (from.level === 'unknown' || to.level === 'unknown') return;
  if (to.rank > from.rank) return 'Upward';
}
