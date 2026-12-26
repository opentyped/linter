import styled from "@emotion/styled";

export const Code = styled.pre`
  && {
    overflow: auto;
    tab-size: 2;
    position: relative;
    display: flex;
    align-items: flex-start;
    padding: 0.5lh 0;
    max-height: none;
    background: var(--plane);
    font: 13px/1.65 var(--mono);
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

export const Highlight = styled.mark(({ line }: { line: number }) => ({
  top: `${line + 0.5}lh`,
}));
