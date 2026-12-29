import { useCallback, useState } from 'react';

import { Loading } from '@/_components/loading';
import { MarkdownPreview } from '@/_components/markdown';
import { Status } from '@/_components/status';
import { getDescription } from '@/api/http';
import { useResource } from '@/store/app';

import type { Rule } from './model';

export function Reference({ rule }: { rule: Rule }) {
  const [attempt, retry] = useState(0);
  const read = useCallback(
    async (signal: AbortSignal) => {
      const description = await getDescription(rule.name, signal);
      if (!description.about.trim()) throw new Error('No description available for this rule.');
      return description;
    },
    [rule],
  );
  const { data, error } = useResource(read, attempt);
  if (error !== undefined)
    return (
      <Status
        error={error}
        retry={() => {
          retry((n) => n + 1);
        }}
      />
    );
  if (!data) return <Loading label="Loading rule description…" inline />;
  const { about, example, note } = data;
  return (
    <div className="reference">
      {note && <p className="note">{note}</p>}
      <MarkdownPreview value={about} />
      {example && (
        <details>
          <summary>Example findings</summary>
          <h4>Input</h4>
          <pre>{example.spec}</pre>
          <h4>Recorded findings</h4>
          <pre>{example.findings}</pre>
        </details>
      )}
    </div>
  );
}
