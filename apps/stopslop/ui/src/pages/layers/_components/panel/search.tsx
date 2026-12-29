import type { KeyboardEvent } from 'react';

import type { Repo } from '@/api';

import type { Box } from '../map/tree';
import type { Unit, View } from '../map/units';
import type { Actions } from './head';
import { List } from './list';

type Match = { key: string; caption: string; exact: boolean; view?: View };

export function matches(repo: Repo, boxes: Box[], query: string, units: Unit[] = []): Match[] {
  const term = query.trim().toLowerCase();
  if (!term) return [];
  const words = term.split(/\s+/);
  const match = (text: string) => words.every((word) => text.toLowerCase().includes(word));
  const files = repo.files
    .filter((file) => match(file.path))
    .map(({ path }) => ({
      key: path,
      caption: path,
      exact: path.toLowerCase() === term,
    }));
  const groups = boxes
    .filter((box) => match(`${box.name} ${box.key} ${box.layer ?? ''}`))
    .map(({ name, key }) => ({
      key,
      caption: `Group · ${key.startsWith('cluster ') ? name : key}`,
      exact: name.toLowerCase() === term || key.toLowerCase() === term,
    }));
  const found = units
    .filter((unit) => match(`${unit.name} ${unit.layer} ${unit.level}`))
    .map<Match>(({ name, key, label }) => ({
      key,
      caption: `Unit · ${label}`,
      exact: name.toLowerCase() === term,
      view: 'levels',
    }));
  return [...found, ...files, ...groups].sort((a, b) => Number(b.exact) - Number(a.exact));
}

export function searchKey(event: KeyboardEvent<HTMLDivElement>, input: HTMLInputElement | null) {
  const { currentTarget, target, key } = event;
  if (key !== 'ArrowUp' && key !== 'ArrowDown') return;
  if (!(target instanceof HTMLElement) || event.nativeEvent.isComposing) return;
  const destination =
    target === input && key === 'ArrowDown'
      ? currentTarget.querySelector<HTMLButtonElement>('.matches li button')
      : adjacent(target, key, input);
  if (!destination) return;
  event.preventDefault();
  destination.focus();
}

function adjacent(target: HTMLElement, key: string, input: HTMLInputElement | null) {
  const row = target.closest('.matches li');
  if (!row) return;
  if (key === 'ArrowDown') return row.nextElementSibling?.querySelector('button');
  return row.previousElementSibling?.querySelector('button') ?? input;
}

type Props = { results: Match[]; onSelect: Actions['onSelect'] };

export function Search({ results, onSelect }: Props) {
  const unit = results.length === 1 ? 'match' : 'matches';
  return (
    <section className="fill matches">
      <p role="status">
        {results.length ? `${results.length.toLocaleString()} ${unit}` : 'No matches found.'}
      </p>
      <List key={results[0]?.key} items={results} size={36}>
        {({ key, caption, view }) => (
          <button
            onClick={() => {
              onSelect(key, view);
            }}
          >
            {caption}
          </button>
        )}
      </List>
    </section>
  );
}
