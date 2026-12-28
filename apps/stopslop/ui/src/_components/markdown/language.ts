import {
  HighlightStyle,
  StreamLanguage,
  type StringStream,
  syntaxHighlighting,
} from '@codemirror/language';
import { tags } from '@lezer/highlight';

function fenced(line: string, state: { fence: string }) {
  const match = /^ {0,3}(`{3,}|~{3,})(.*)$/.exec(line);
  const marker = match?.[1];
  const rest = match?.[2] ?? '';
  if (state.fence) {
    if (marker?.startsWith(state.fence) && !rest.trim()) state.fence = '';
    return true;
  }
  if (!marker || (marker.startsWith('`') && rest.includes('`'))) return false;
  state.fence = marker;
  return true;
}

// Highlight common Markdown constructs incrementally. The preview handles full GFM parsing.
const markdown = StreamLanguage.define({
  name: 'markdown',
  startState: () => ({ fence: '' }),
  token(stream, state) {
    if (!stream.sol()) return inline(stream);
    if (fenced(stream.string, state)) {
      stream.skipToEnd();
      return 'monospace';
    }
    if (stream.match(/^ {0,3}#{1,6}(?:\s|$)/)) {
      stream.skipToEnd();
      return 'heading';
    }
    if (stream.match(/^\s*(?:[-+*]|\d+\.|>)\s+/)) return 'list';
    return inline(stream);
  },
});

export const language = [
  markdown,
  syntaxHighlighting(
    HighlightStyle.define([
      { tag: [tags.heading, tags.list], color: 'var(--md-blue)', fontWeight: 'bold' },
      { tag: tags.strong, fontWeight: 'bold' },
      { tag: tags.emphasis, fontStyle: 'italic' },
      { tag: tags.link, color: 'var(--md-blue)', textDecoration: 'underline' },
      { tag: tags.monospace, color: 'light-dark(#825099, #d5afff)' },
    ]),
  ),
];

function inline(stream: StringStream) {
  if (stream.match(/^`[^`]+`/)) return 'monospace';
  if (stream.match(/^\*\*[^*]+\*\*/)) return 'strong';
  if (stream.match(/^\*[^*]+\*/)) return 'emphasis';
  if (stream.match(/^\[[^\]]*\]\([^)]*\)/)) return 'link';
  stream.next();
  stream.eatWhile(/[^*`\[]/);
  return null;
}
