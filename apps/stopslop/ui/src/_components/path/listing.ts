import { useCallback, useContext, useState } from 'react';

import { code, type Group } from '@/api/code';
import { createSelection } from '@/api/http';
import { ProjectVersion, useResource } from '@/store/app';

import { directoryName, parentOf, type PathKind } from './model';

export type Choice = { path: string; target: string; line?: number };

export type Entry = Choice & { label: string; kind: 'directory' | 'file' | 'symbol' };

export type Options = {
  kind: PathKind;
  folders?: readonly string[];
  symbols?: boolean;
  validate?: (path: string) => string | undefined;
};

export type Place = { path: string; file?: boolean };

export function startingFolder(value: string, folders?: readonly string[]) {
  const path = value.replace(/^\.\//, '').split(':')[0] ?? '';
  if (folders?.includes(path)) return path;
  const parent = parentOf(path);
  if (folders && !folders.includes(parent)) return '.';
  return /(^|\/)\.\.(\/|$)|^\/|\\/.test(parent) ? '.' : parent;
}

function entries({ path, items }: Group, kind: PathKind, file?: boolean): Entry[] {
  const result: Entry[] = [];
  for (const { role, label, target, line } of items) {
    if (file) {
      if (line) result.push({ path, target, label: label || target, line, kind: 'symbol' });
    } else if (role === 'directory' || (role === 'file' && kind !== 'directory')) {
      const name = target.replace(/^\.\//, '').replace(/\/$/, '');
      result.push({ path: name, target: name, label: name, kind: role });
    }
  }
  return result;
}

type Filter = { term: string; offset: number };

// The document catalog includes directories that may have no indexed code.
function catalog(folders: readonly string[], folder: string, { term, offset }: Filter) {
  const paths = folders.filter((path) =>
    term
      ? directoryName(path).toLowerCase().includes(term)
      : path !== '.' && parentOf(path) === folder,
  );
  const end = offset + 100;
  const rows = paths
    .slice(offset, end)
    .map((path): Entry => ({ path, target: path, label: path, kind: 'directory' }));
  return { rows, next: paths.length > end ? end : undefined, notice: undefined };
}

export function useListing(place: Place, options: Options, filter: Filter) {
  const { path, file } = place;
  const { folders, kind } = options;
  const { offset } = filter;
  const [attempt, retry] = useState(0);
  const version = useContext(ProjectVersion);
  const load = useCallback(
    async (signal: AbortSignal) => {
      const outline = { targets: [path], offset, kind: kind === 'directory' ? kind : undefined };
      const { files, next, notice } = await createSelection({ [code.outline]: outline }, signal);
      const rows = files.flatMap((group) => entries(group, kind, file));
      rows.sort((a, b) => Number(b.kind === 'directory') - Number(a.kind === 'directory'));
      return { rows, next, notice };
    },
    [path, file, offset, kind],
  );
  const { data, error } = useResource(load, version + attempt, !folders);
  const term = filter.term.trim().toLowerCase();
  const page = folders ? catalog(folders, path, { term, offset }) : data;
  const rows = folders
    ? page?.rows
    : page?.rows.filter((entry) => entry.label.toLowerCase().includes(term));
  return {
    ...page,
    rows,
    error,
    retry: () => {
      retry((n) => n + 1);
    },
  };
}
