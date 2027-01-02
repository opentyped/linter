import styled from '@emotion/styled';
import { Fragment, type ReactElement, type ReactNode } from 'react';

import { MarkdownResult } from '../instructions';
import type { Artifact } from '../model';
import { readableName } from '../workflow';
import { Text } from './styles';
import { cell, table } from './table';

const Identifier = styled.details`
  color: var(--soft);
  font-size: 12px;
  min-width: 0;
  summary {
    padding: 3px 0;
  }
  code {
    display: block;
    padding: 4px 8px;
    background: var(--plane);
    border-radius: 4px;
    color: var(--ink);
  }
`;

export function Reference({ label, value }: { label: string; value: string }) {
  const short = value
    .split('..')
    .map((part) => part.slice(0, 9))
    .join('..');
  return (
    <Identifier>
      <summary title={value}>
        {label} · <samp>{short}</samp>
      </summary>
      <code>{value}</code>
    </Identifier>
  );
}

const Fields = styled.dl`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 5px;
  margin: 0;
  dt {
    font-weight: 600;
    color: var(--accent);
  }
  dd {
    white-space: pre-wrap;
    margin: 0 0 8px;
  }
`;

function fields(entries: Iterable<readonly [string, ReactNode]>) {
  return (
    <Fields>
      {Array.from(entries, ([label, body]) => (
        <Fragment key={label}>
          <dt>{label || '""'}</dt>
          <dd>{body}</dd>
        </Fragment>
      ))}
    </Fields>
  );
}

export function Verification({ value }: { value: unknown }) {
  if (value == null) return null;
  if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean')
    return <span>{String(value)}</span>;
  if (typeof value !== 'object') return null;
  if (Array.isArray(value))
    return (
      <ul>
        {value.map((item: unknown, index) => (
          <li key={index}>
            <Verification value={item} />
          </li>
        ))}
      </ul>
    );
  const values: [string, unknown][] = Object.entries(value);
  const entries = values.filter(
    ([, item]) => item != null && (typeof item !== 'object' || Object.keys(item).length > 0),
  );
  if (entries.length === 1 && entries[0]?.[0] === 'reason')
    return <Verification value={entries[0][1]} />;
  if (!entries.length) return <small>No additional checks</small>;
  return fields(
    entries.map(
      ([key, item]) => [readableName(key), <Verification key={key} value={item} />] as const,
    ),
  );
}

function report(name: string, value: unknown): ReactElement | undefined {
  if (Array.isArray(value)) return table(name, value);
  if (!value || typeof value !== 'object') return;
  const entries: [string, unknown][] = Object.entries(value);
  const items = entries.map(([key, item]) => ({
    key,
    item,
    preview: report(key, item),
  }));
  if (items.some(({ preview }) => preview)) {
    return fields(items.map(({ key, item, preview }) => [key, preview ?? cell(item)] as const));
  }
}

function preview(text: string, name: string) {
  let value: unknown;
  try {
    value = JSON.parse(text, (_, item: unknown) => {
      // Keep large identifiers verbatim rather than showing a rounded number.
      if (typeof item === 'number' && Math.abs(item) > Number.MAX_SAFE_INTEGER) {
        throw new RangeError('Unsafe JSON number');
      }
      return item;
    });
  } catch {
    return;
  }
  if (!value || typeof value !== 'object') return;
  const entries = Object.entries(value);
  if (Array.isArray(value) || !entries.every(([, field]) => typeof field === 'string')) {
    return report(name, value);
  }
  if (!entries.length) return;
  const values = new Map<string, string>(entries);
  if (name === 'reviews') return fields(values);
  if (entries.length === 1) {
    const body = values.get('text');
    if (body) return <Text tabIndex={0}>{body}</Text>;
  }
  const keys = ['decision', 'action', 'next'];
  if (entries.length === keys.length && keys.every((key) => values.has(key))) {
    return fields(
      keys.map((key) => [key.slice(0, 1).toUpperCase() + key.slice(1), values.get(key)] as const),
    );
  }
}

export function Evidence({ text, output }: { text: string; output?: Artifact }) {
  if (output?.kind === 'text') return <MarkdownResult text={text} />;
  const content = output?.kind === 'data' && preview(text, output.name);
  const raw = <Text tabIndex={0}>{text}</Text>;
  if (!content) return raw;
  return (
    <>
      {content}
      <details>
        <summary>Stored JSON</summary>
        {raw}
      </details>
    </>
  );
}
