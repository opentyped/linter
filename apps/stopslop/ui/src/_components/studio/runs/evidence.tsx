import styled from '@emotion/styled';
import { Fragment } from 'react';

import { Text } from './styles';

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
  gap: 5px;
  dt {
    font-weight: 600;
    color: var(--accent);
  }
  dd {
    white-space: pre-wrap;
    margin: 0 0 8px;
  }
`;

function preview(text: string, name: string) {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return;
  }
  if (!value || typeof value !== 'object' || Array.isArray(value)) return;
  const fields = Object.entries(value);
  if (!fields.length || !fields.every(([, field]) => typeof field === 'string')) return;
  const values = new Map<string, string>(fields);
  if (name === 'reviews') return values;
  if (fields.length === 1) return values.get('text');
  const keys = ['decision', 'action', 'next'];
  if (fields.length === keys.length && keys.every((key) => values.has(key))) {
    return new Map(
      keys.map((key) => [key.slice(0, 1).toUpperCase() + key.slice(1), values.get(key)]),
    );
  }
}

export function Evidence({ text, name }: { text: string; name?: string }) {
  const content = name && preview(text, name);
  const raw = <Text tabIndex={0}>{text}</Text>;
  if (!content) return raw;
  return (
    <>
      {typeof content === 'string' ? (
        <Text tabIndex={0}>{content}</Text>
      ) : (
        <Fields>
          {Array.from(content, ([label, body]) => (
            <Fragment key={label}>
              <dt>{label}</dt>
              <dd>{body}</dd>
            </Fragment>
          ))}
        </Fields>
      )}
      <details>
        <summary>Stored JSON</summary>
        {raw}
      </details>
    </>
  );
}
