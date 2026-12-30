import TextField from '@mui/material/TextField';
import { useId, useState } from 'react';

import { toolPaths } from '@/_components/path/model';
import { code, type Mode, type Query } from '@/api/code';

import * as S from './styles';

// Outline accepts both individual declaration kinds and the function and type groups.
const kinds = [
  'file',
  'directory',
  'function',
  'type',
  'module',
  'class',
  'struct',
  'union',
  'interface',
  'trait',
  'impl',
  'enum',
  'enum-member',
  'type-alias',
  'method',
  'field',
  'constant',
  'variable',
  'macro',
];

export function SymbolKind({ previous }: { previous?: Query }) {
  return (
    <TextField
      name="kind"
      defaultValue={previous?.mode === code.outline ? (previous.kind ?? '') : ''}
      label="Symbol kind"
      select
      slotProps={{ select: { native: true }, inputLabel: { shrink: true } }}
    >
      <option value="">All kinds</option>
      {kinds.map((kind) => (
        <option key={kind} value={kind}>
          {kind}
        </option>
      ))}
    </TextField>
  );
}

const ranges = {
  [code.search]: { min: 1, max: 100, placeholder: '20', label: 'Results per page' },
  [code.outline]: { min: 0, max: 0xffffffff, placeholder: 'Auto', label: 'Nested declarations' },
  [code.expand]: { min: 0, max: 3, placeholder: '0', label: 'Dependency levels' },
  [code.impact]: { min: 1, max: 10, placeholder: '3', label: 'Levels of callers' },
};

function amount(previous?: Query) {
  return (previous?.mode === code.search ? previous.limit : previous?.depth) ?? '';
}

export function Options({ mode, previous }: { mode: Mode; previous?: Query }) {
  const search = mode === code.search;
  const size = search ? 'limit' : 'depth';
  const { label, ...range } = ranges[mode];
  const hint = useId();
  const initial = previous?.mode === code.expand ? previous.context : undefined;
  const [lines, setLines] = useState(String(initial ?? ''));
  return (
    <S.Options
      onInvalidCapture={(event) => {
        event.currentTarget.open = true;
      }}
    >
      <summary>
        {mode === code.expand ? (lines ? `Surrounding lines · ${lines}` : 'Source options') : label}
      </summary>
      <label>
        {mode === code.expand ? label : search ? 'Results' : 'Levels'}{' '}
        <input
          aria-label={label}
          type="number"
          {...range}
          name={size}
          disabled={!!lines}
          defaultValue={amount(previous)}
        />
      </label>
      {mode === code.expand && (
        <>
          <label>
            Lines around selection
            <input
              aria-describedby={hint}
              type="number"
              name="context"
              min={0}
              max={30}
              value={lines}
              placeholder="Off"
              onChange={(event) => {
                setLines(event.target.value);
              }}
            />
          </label>
          <small id={hint}>
            For a file and line, show up to 30 lines on each side. Clear to follow dependencies.
          </small>
        </>
      )}
    </S.Options>
  );
}

function number(data: FormData, key: string) {
  const value = data.get(key);
  return value ? Number(value) : undefined;
}

export function formQuery(mode: Mode, data: FormData): Query {
  const text = (name: string) => {
    const value = data.get(name);
    return typeof value === 'string' ? value.trim() : '';
  };
  if (mode === code.search)
    return {
      mode,
      query: text('query'),
      within: text('within') || undefined,
      limit: number(data, 'limit'),
    };
  const targets = toolPaths(text('targets'), true);
  const depth = number(data, 'depth');
  if (mode === code.outline) return { mode, targets, depth, kind: text('kind') || undefined };
  if (mode === code.expand) {
    const context = number(data, 'context');
    if (context !== undefined) return { mode, targets, context };
  }
  return { mode, targets, depth };
}

export function queryIssue(query: Query) {
  if (query.mode === code.search)
    return query.query.replace(/^(?:\.\/)+/u, '') ? '' : 'Enter a search term.';
  if (!query.targets.length) return 'Choose at least one target.';
  if (query.mode === code.expand && query.context != null) {
    if (query.targets.some((target) => !/^.+:\d{1,10}$/u.test(target)))
      return 'Context needs a line number on every target, such as src/main.rs:12.';
  }
  return '';
}
