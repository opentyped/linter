import { useMemo, useState } from 'react';

import { unassigned } from '@/_components/status';
import type { File, Repo } from '@/api';
import { hues } from '@/theme';

import type { Grouping } from './tree';

export type View = 'levels' | Grouping;

export const direction = { usedBy: '← Used by', uses: '→ Uses' };

type Branch = { key: string; label: string; files: File[]; layer: string; depth: number };

export type Unit = Omit<Repo['levels'][number], 'files' | 'uses'> & {
  key: string;
  label: string;
  files: File[];
  uses: Unit[];
  usedBy: Unit[];
  outside: Branch[];
};

export type Parent = Pick<Unit, 'key' | 'label'>;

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
    const files = group.map((unit) => unit.files[0]?.path ?? unit.layer);
    const root = pathPrefix(files);
    const paths = files.map((path) => path.slice(root.length));
    const parts = paths.map((path) => path.split('/')[0]);
    const labels = new Set(parts).size === group.length ? parts : paths;
    for (const [index, unit] of group.entries()) {
      unit.label = `${unit.name} · ${labels[index] ?? unit.layer}`;
    }
  }
}

// A leading slash distinguishes a group from a repository-relative file path.
// Only root units need a layer address. Folder names are unique among their siblings.
function unitKey(level: Repo['levels'][number], members: File[], root: boolean) {
  const first = members[0];
  if (first && !level.parts.length && members.length === 1) return first.path;
  if (!root) return '/' + level.name;
  const path = level.layer.split(' / ').map(encodeURIComponent).join('/');
  return '/' + path + (level.instance ? '@' + level.instance : '');
}

// Resolve the server's indices before sorting.
function units(levels: Repo['levels'], files: File[], outside: Branch[], root = false) {
  if (!Array.isArray(levels)) return [];
  const all = levels.map<Unit>((level) => {
    const members = level.files.flatMap((index) => files[index] ?? []);
    const key = unitKey(level, members, root);
    return { ...level, key, label: level.name, files: members, uses: [], usedBy: [], outside };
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
  return all;
}

// Older links used the displayed name, sometimes qualified by a path.
function matchesParent(unit: Unit, value: string) {
  if (value.startsWith('/')) return unit.key === value;
  if (unit.label === value || unit.name === value) return true;
  const prefix = unit.name + ' · ';
  if (unit.label !== unit.name || !value.startsWith(prefix)) return false;
  const suffix = value.slice(prefix.length);
  const path = unit.files[0]?.path;
  return path && (path.split('/').includes(suffix) || ('/' + path).endsWith('/' + suffix));
}

function branchPath(parent: string[], unit: Unit) {
  return parent.length ? [...parent, unit.name] : [unit.layer, unit.instance ?? ''];
}

export function descend(repo: Repo, scope: string[]) {
  const parents: Parent[] = [];
  const outside: Branch[] = [];
  let path: string[] = [];
  let all = units(repo.levels, repo.files, outside, true);
  for (const value of scope) {
    const [next, other] = all.filter((item) => matchesParent(item, value));
    if (other || !next?.parts.length) break;
    // Siblings left behind at each step are disjoint and share a return depth.
    for (const item of all) {
      if (item === next) continue;
      const parts = branchPath(path, item);
      const key = JSON.stringify(parts);
      const label = parts.filter(Boolean).join(' / ') || item.name;
      const layer = item.layer || unassigned;
      outside.push({ key, label, files: item.files, layer, depth: parents.length });
    }
    path = branchPath(path, next);
    parents.push({ key: next.key, label: next.label });
    all = units(next.parts, repo.files, outside);
  }
  for (const item of all) item.layer ||= unassigned;
  all.sort((a, b) => b.rank - a.rank);
  return { parents, all, outside, unresolved: parents.length !== scope.length };
}

const tones = new Map([
  ['entrypoint', '--layer-0'],
  ['domain', '--layer-6'],
  ['external', '--layer-1'],
  ['std', '--layer-2'],
]);

// A unit can span several inner file layers. Keep the two treemaps' filter
// together, and filter Levels by the addresses actually present on its rows.
export function useFilters(
  repo: Repo,
  by: View,
  { all, outside, unresolved }: ReturnType<typeof descend>,
) {
  const maps = useState<ReadonlySet<string>>(new Set());
  const levels = useState<ReadonlySet<string>>(new Set());
  const showing = by === 'levels';
  const [filtered, updateHidden] = showing ? levels : maps;
  const colors = useMemo(() => {
    if (!showing) return hues(repo);
    return new Map(all.map(({ layer, level }) => [layer, tones.get(level) ?? '--layer-other']));
  }, [showing, repo, all]);
  const hidden = useMemo(
    () => (showing ? filtered.intersection(new Set(colors.keys())) : filtered),
    [filtered, colors, showing],
  );
  const visible = useMemo(
    () => (showing ? all.filter((unit) => !hidden.has(unit.layer)) : []),
    [all, hidden, showing],
  );

  function setHidden(next: ReadonlySet<string>) {
    updateHidden(filtered.difference(hidden).union(next));
  }

  function find(path: string) {
    if (!path || unresolved) return;
    const [unit, other] = all.filter((item) =>
      path.startsWith('/') ? item.key === path : item.files.some((file) => file.path === path),
    );
    return other ? undefined : unit;
  }

  function showLayer(mode: View, layer?: string) {
    const [filtered, update] = mode === 'levels' ? levels : maps;
    if (layer && filtered.has(layer)) update(filtered.difference(new Set([layer])));
  }

  function reveal(path: string, mode: View) {
    const target = mode === 'levels' ? find(path) : repo.byPath.get(path);
    showLayer(mode, target?.layer);
  }

  function destination(address: string, next: View) {
    const unit = find(address);
    const file = repo.byPath.get(address);
    if (next !== 'levels') return { path: (file ?? unit?.files[0])?.path ?? '' };
    const branch = !unit && file ? outside.find((item) => item.files.includes(file)) : undefined;
    const target = unit ?? branch;
    if (!target) return { path: '' };
    showLayer(next, target.layer);
    return { path: address, depth: branch?.depth };
  }

  return { hidden, setHidden, colors, visible, find, reveal, destination };
}

export function flow(from: Unit, to: Unit) {
  if (from.rank === to.rank && from.level === to.level) return 'Cycle';
  if (from.level === 'unknown' || to.level === 'unknown') return;
  if (to.rank > from.rank) return 'Upward';
}
