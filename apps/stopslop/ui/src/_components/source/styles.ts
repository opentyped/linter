import styled from '@emotion/styled';

export const Code = styled.pre`
  && {
    overflow: auto;
    tab-size: 2;
    white-space: pre;
    padding: 0;
    max-height: none;
    background: var(--plane);
    font: var(--editor-size)/1.65 var(--editor);
  }
  b {
    position: sticky;
    left: 0;
    background: var(--plane);
    user-select: none;
    border-right: 1px solid var(--line);
    font-weight: 400;
    text-align: right;
    color: var(--soft);
    padding-inline: 1.25em;
    z-index: 1;
  }
  b:has(button) {
    padding: 0;
  }
  b button {
    display: block;
    width: 100%;
    padding: 0 1em;
    font: inherit;
    text-align: right;
    color: inherit;
    border: 0;
    background: none;
    cursor: pointer;
    &:hover,
    &:focus-visible,
    &[aria-pressed='true'] {
      color: var(--accent);
      background: var(--selected);
    }
  }
  mark {
    position: absolute;
    inset-inline: 0;
    height: 1lh;
    background: var(--selected);
  }
  samp {
    position: relative;
    font: inherit;
    padding-inline: 1.25em;
  }
  samp span,
  samp span:hover {
    display: inline;
    background: transparent;
    padding: 0;
  }
  .hljs-comment {
    color: var(--soft);
    font-style: italic;
  }
  & :is(.hljs-keyword, .hljs-literal, .hljs-meta) {
    color: light-dark(#863395, #d8a0f4);
  }
  & :is(.hljs-title, .hljs-attr, .hljs-built_in) {
    color: var(--accent);
  }
  & :is(.hljs-string, .hljs-type) {
    color: light-dark(#087358, #78dbc3);
  }
  .hljs-number {
    color: light-dark(#ac4912, #efb778);
  }
`;

// The line marker spans the whole source even after horizontal scrolling.
export const Lines = styled.span`
  position: relative;
  display: flex;
  align-items: flex-start;
  width: max-content;
  min-width: 100%;
  padding: 0.5lh 0;
`;

export const Highlight = styled.mark(({ line }: { line: number }) => ({
  top: `${line + 0.5}lh`,
}));
