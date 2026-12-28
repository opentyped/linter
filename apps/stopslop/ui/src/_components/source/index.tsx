import hljs from 'highlight.js/lib/core';
import csharp from 'highlight.js/lib/languages/csharp';
import dart from 'highlight.js/lib/languages/dart';
import elixir from 'highlight.js/lib/languages/elixir';
import go from 'highlight.js/lib/languages/go';
import java from 'highlight.js/lib/languages/java';
import json from 'highlight.js/lib/languages/json';
import kotlin from 'highlight.js/lib/languages/kotlin';
import php from 'highlight.js/lib/languages/php';
import python from 'highlight.js/lib/languages/python';
import rust from 'highlight.js/lib/languages/rust';
import scala from 'highlight.js/lib/languages/scala';
import sql from 'highlight.js/lib/languages/sql';
import typescript from 'highlight.js/lib/languages/typescript';
import xml from 'highlight.js/lib/languages/xml';
import { memo } from 'react';

import { type Item, sourceWindow } from '@/api/code';

import * as S from './styles';

const languages = {
  csharp,
  dart,
  elixir,
  go,
  java,
  json,
  kotlin,
  php,
  python,
  rust,
  scala,
  sql,
  typescript,
  xml,
};
for (const [name, language] of Object.entries(languages)) hljs.registerLanguage(name, language);
hljs.registerAliases(['tsx', 'jsx', 'js', 'mjs', 'cjs', 'mts', 'cts'], {
  languageName: 'typescript',
});

type Range = {
  start: number;
  end: number;
  pick?: (line: number, extend: boolean) => void;
};

function Gutter({ lines, range }: { lines: number[]; range?: Range }) {
  if (!range?.pick) return <b aria-hidden="true">{lines.join('\n')}</b>;
  const { pick } = range;
  return (
    <b>
      {lines.map((n) => (
        <button
          key={n}
          type="button"
          aria-label={`Select line ${n}`}
          aria-pressed={n >= range.start && n <= range.end}
          onClick={(event) => {
            pick(n, event.shiftKey);
          }}
        >
          {n}
        </button>
      ))}
    </b>
  );
}

type Props = { item: Pick<Item, 'target' | 'source' | 'line'>; range?: Range };

const Syntax = memo(function Syntax({ code, language }: { code: string; language: string }) {
  if (!hljs.getLanguage(language)) return <samp>{code}</samp>;
  return <samp dangerouslySetInnerHTML={{ __html: hljs.highlight(code, { language }).value }} />;
});

function revealRange(node: HTMLPreElement | null) {
  const mark = node?.querySelector('mark');
  if (node && mark) node.scrollTop = Math.max(0, mark.offsetTop - node.clientHeight / 4);
}

export default memo(function Source({ item, range }: Props) {
  const { target, source } = item;
  const { code, count, line, focus } = sourceWindow(item);
  const language = target.replace(/:\d+$/, '').split('.').at(-1) ?? '';
  if (source === undefined) return null;
  let description: string | undefined;
  if (range) description = `Highlighted lines ${range.start}–${range.end}`;
  else if (focus !== undefined) {
    const label = `Highlighted line ${line + focus}`;
    const text = code.split(/\r?\n/)[focus];
    description = text?.trim() ? `${label}: ${text}` : `${label} is blank`;
  }
  return (
    <S.Code
      ref={range && revealRange}
      tabIndex={0}
      role="group"
      aria-label={target}
      aria-description={description}
    >
      <S.Lines>
        <Gutter lines={Array.from({ length: count }, (_, i) => i + line)} range={range} />
        {range ? (
          <S.Highlight
            line={range.start - line}
            data-line={range.start}
            data-end-line={range.end}
            style={{ height: `${range.end - range.start + 1}lh` }}
            aria-hidden="true"
          />
        ) : (
          focus !== undefined && (
            <S.Highlight line={focus} data-line={focus + line} aria-hidden="true" />
          )
        )}
        <Syntax {...{ code, language }} />
      </S.Lines>
    </S.Code>
  );
});
