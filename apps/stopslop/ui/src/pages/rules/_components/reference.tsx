import { useCallback, useState } from 'react';

import { Loading } from '@/_components/loading';
import { MarkdownPreview } from '@/_components/markdown';
import { Status } from '@/_components/status';
import { rawTool } from '@/api/http';
import { rulesTool } from '@/api/tools';
import { useResource } from '@/store/app';

import type { Rule } from './model';

// arch_rules formats one Markdown description followed by an optional plain-text
// release example and provenance note. Keep unfamiliar descriptions intact.
function reference(text: string, name: string) {
  const note = /\n\n(this is the release's: [\s\S]*|to have it: stopslop add [^\n]*)$/.exec(text);
  const body = text.slice(0, note?.index).trim();
  const example = /\n\nHeld against its example:\n\n([\s\S]*?)\n\nit finds:\n\n([\s\S]*)$/.exec(
    body,
  );
  const about = body.slice(0, example?.index).trim();
  const block = /\n\n```kdl\n([\s\S]*?)\n```(?=\n|$)/.exec(about);
  const prose = block ? about.replace(block[0], '').trim() : about;
  const prefix = '`' + name + '`: ';
  return {
    about: prose.startsWith(prefix)
      ? prose.slice(prefix.length).replace(/^[a-z]/, (letter) => letter.toUpperCase())
      : prose,
    syntax: block?.[1],
    spec: example?.[1],
    findings: example?.[2],
    note: note?.[1],
  };
}

// A fresh architecture read creates new rule objects, invalidating the cache.
const descriptions = new WeakMap<Rule, ReturnType<typeof reference>>();

async function describe(rule: Rule, signal: AbortSignal) {
  const cached = descriptions.get(rule);
  if (cached) return cached;
  const text = await rawTool(rulesTool, { names: [rule.name] }, signal);
  if (!text.trim()) throw new Error('No description available for this rule.');
  const result = reference(text.trim().replaceAll('\r\n', '\n'), rule.name);
  if (!signal.aborted) descriptions.set(rule, result);
  return result;
}

export function Reference({ rule }: { rule: Rule }) {
  const [attempt, retry] = useState(0);
  const read = useCallback((signal: AbortSignal) => describe(rule, signal), [rule]);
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
  const { about, syntax, spec, findings, note } = data;
  return (
    <div className="reference">
      {note && <p className="note">{note}</p>}
      <MarkdownPreview value={about} />
      {syntax && (
        <details open={syntax.split('\n').length <= 3}>
          <summary>Example configuration</summary>
          <pre>{syntax}</pre>
        </details>
      )}
      {spec && (
        <details>
          <summary>Example findings</summary>
          <pre>{spec}</pre>
          <h4>Reported for this example</h4>
          <pre>{findings}</pre>
        </details>
      )}
    </div>
  );
}
