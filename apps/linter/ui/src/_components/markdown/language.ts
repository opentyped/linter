import {
  type StringStream,
  HighlightStyle,
  StreamLanguage,
  syntaxHighlighting,
} from "@codemirror/language";
import { tags } from "@lezer/highlight";

// Highlight common Markdown constructs incrementally. The preview handles full GFM parsing.
const markdown = StreamLanguage.define({
  name: "markdown",
  startState: () => ({ fence: "" }),
  token(stream, state) {
    if (!stream.sol()) return inline(stream);
    const fence = /^ {0,3}(`{3,}|~{3,})/.exec(stream.string)?.[1];
    if (fence || state.fence) {
      if (fence?.startsWith(state.fence)) state.fence = state.fence ? "" : fence;
      stream.skipToEnd();
      return "monospace";
    }
    if (stream.match(/^ {0,3}#{1,6}(?:\s|$)/)) {
      stream.skipToEnd();
      return "heading";
    }
    if (stream.match(/^\s*(?:[-+*]|\d+\.|>)\s+/)) return "list";
    return inline(stream);
  },
});

export const language = [
  markdown,
  syntaxHighlighting(
    HighlightStyle.define([
      { tag: [tags.heading, tags.list], color: "var(--md-blue)", fontWeight: "bold" },
      { tag: tags.strong, fontWeight: "bold" },
      { tag: tags.emphasis, fontStyle: "italic" },
      { tag: tags.link, color: "var(--md-blue)", textDecoration: "underline" },
      { tag: tags.monospace, color: "light-dark(#825099, #d5afff)" },
    ]),
  ),
];

function inline(stream: StringStream) {
  if (stream.match(/^`[^`]+`/)) return "monospace";
  if (stream.match(/^\*\*[^*]+\*\*/)) return "strong";
  if (stream.match(/^\*[^*]+\*/)) return "emphasis";
  if (stream.match(/^\[[^\]]*\]\([^)]*\)/)) return "link";
  stream.next();
  stream.eatWhile(/[^*`\[]/);
  return null;
}
