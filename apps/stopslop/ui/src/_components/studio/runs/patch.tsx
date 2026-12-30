import styled from '@emotion/styled';
import { Button } from '@mui/material';
import { Fragment } from 'react';

const statuses = {
  A: 'Added',
  M: 'Modified',
  D: 'Deleted',
  R: 'Renamed',
  C: 'Copied',
  T: 'Type changed',
};

type Status = keyof typeof statuses;
type Tone = Status | 'file' | 'path' | 'hunk' | 'meta' | 'context';

export type Continuation = { hunk: boolean; prefix: string };

function fileStatus(line: string): Tone {
  const match = /^([AMDRCT])\d*\t/.exec(line);
  return match ? (match[1] as Status) : 'context';
}

function syntax(line: string, hunk: boolean): Tone {
  if (line.startsWith('diff --git ')) return 'file';
  if (line.startsWith('@@')) return 'hunk';
  if (!hunk && /^(---|\+\+\+) /.test(line)) return 'path';
  if (line.startsWith('+')) return 'A';
  if (line.startsWith('-')) return 'D';
  if (
    /^(index |(?:new|deleted|old) file mode |(?:old|new) mode |rename |copy |similarity |Binary files |GIT binary patch|\\ )/.test(
      line,
    )
  )
    return 'meta';
  return 'context';
}

// A page may start midway through a line. Carry only the prefix needed to
// identify its syntax. The rendered strings always come from this page alone.
export function parsePatch(text: string, summary: boolean, start?: Continuation) {
  let hunk = start?.hunk ?? false;
  const counts = new Map<Status, number>();
  const lines = text.split('\n');
  let prefix = start?.prefix ?? '';
  const rows = lines.map((line, index) => {
    const head = prefix + line.slice(0, 32);
    const tone = summary ? fileStatus(head) : syntax(head, hunk);
    if (tone === 'file') hunk = false;
    if (tone === 'hunk') hunk = true;
    if (!prefix && tone in statuses) {
      const status = tone as Status;
      counts.set(status, (counts.get(status) ?? 0) + 1);
    }
    prefix = index === lines.length - 1 ? head.slice(0, 32) : '';
    return { line, tone };
  });
  return { rows, counts, summary, continued: !!start?.prefix, end: { hunk, prefix } };
}

const Code = styled.pre`
  margin: 0;
  overflow: auto;
  max-height: 60vh;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--surface);
  color: var(--ink);
  font: 13px/1.6 var(--editor);
  font-variant-ligatures: none;
  tab-size: 4;
  white-space: pre;

  && > code {
    display: block;
    font: inherit;
    user-select: text;
    width: max-content;
    min-width: 100%;
    padding: 5px 0;
  }
  &[data-wrap='true'] > code {
    width: 100%;
    span {
      white-space: pre-wrap;
    }
  }
  span {
    display: inline-block;
    vertical-align: top;
    width: 100%;
    padding: 0 10px;
    box-shadow: inset 3px 0 var(--stripe, transparent);
  }
  [data-tone='file'],
  [data-tone='path'] {
    background: var(--plane);
    font-weight: 600;
  }
  [data-tone='file'] {
    --stripe: var(--accent);
    padding-block: 4px;
  }
  [data-tone='meta'] {
    color: var(--soft);
    background: var(--plane);
  }
  [data-tone='hunk'] {
    color: var(--accent);
    background: var(--selected);
  }
  [data-tone='M'],
  [data-tone='R'],
  [data-tone='T'],
  [data-tone='C'] {
    --stripe: var(--accent);
    background: var(--plane);
    &::first-letter {
      color: var(--accent);
      font-weight: 600;
    }
  }
  [data-tone='A'] {
    --stripe: light-dark(#26945a, #49bf80);
    color: light-dark(#10552e, #baf5ce);
    background: light-dark(#e2f8e9, #153728);
  }
  [data-tone='D'] {
    --stripe: light-dark(#d65454, #f08080);
    color: light-dark(#89202d, #ffd1d6);
    background: light-dark(#ffebed, #49242d);
  }
`;

type PatchProps = { patch: ReturnType<typeof parsePatch>; wrap: boolean };

export function PatchTools({
  patch,
  wrap,
  setWrap,
}: PatchProps & { setWrap: (wrap: boolean) => void }) {
  return (
    <>
      <small>
        {Array.from(patch.counts, ([status, count]) => `${statuses[status]} ${count}`).join(' · ')}
      </small>
      <Button
        size="small"
        sx={{ ml: 'auto' }}
        onClick={() => {
          setWrap(!wrap);
        }}
      >
        {wrap ? 'Disable wrapping' : 'Wrap lines'}
      </Button>
    </>
  );
}

export const changedFiles = 'Changed files';

export function Patch({ patch, wrap }: PatchProps) {
  return (
    <Code tabIndex={0} aria-label={patch.summary ? changedFiles : 'Patch'} data-wrap={wrap}>
      <code>
        {patch.rows.map(({ line, tone }, index) => (
          <Fragment key={index}>
            {index > 0 && '\n'}
            {line && <span data-tone={tone}>{line}</span>}
          </Fragment>
        ))}
      </code>
    </Code>
  );
}
