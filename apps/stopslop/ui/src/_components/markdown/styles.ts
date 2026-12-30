import { css } from '@emotion/react';
import styled from '@emotion/styled';

const palette = css`
  --md-blue: light-dark(#2159cc, #93baff);
  --md-tint: color-mix(in srgb, var(--md-blue) 5%, var(--surface));
`;

export const Editor = styled.div`
  ${palette}
  container-type: inline-size;
  --md-height: var(--md-body, clamp(300px, 60vh, 800px));
  height: var(--md-fill, auto);
  display: flex;
  flex-direction: column;
  color: var(--ink);
  background: var(--surface);
  border: 1px solid var(--edge);
  border-radius: 8px;
  overflow: hidden;
  min-width: 0;
  &[data-compact='true'] {
    --md-body: auto;
    --md-limit: clamp(150px, 30vh, 320px);
    overflow: clip;
  }
  & :is(button, [role='region']):focus-visible,
  .cm-editor.cm-focused {
    outline: 2px solid var(--md-blue);
    outline-offset: -2px;
  }
`;

export const Bar = styled.div`
  &,
  > div {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 2px;
  }
  flex: none;
  justify-content: space-between;
  padding: 5px 10px 5px 14px;
  min-height: 40px;
  font-size: 13px;
  font-weight: 600;
  [data-compact='true'] > & {
    position: sticky;
    top: 0;
    z-index: 2;
    background: var(--surface);
    gap: 4px;
    > span {
      min-width: 110px;
    }
    @container (max-width: 620px) {
      padding: 5px 8px;
      > span {
        min-width: 0;
      }
      > div:not(.modes) {
        order: 1;
        flex-basis: 100%;
      }
      button {
        width: 26px;
        height: 26px;
      }
    }
  }
  button {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 0;
    background: transparent;
    border-radius: 5px;
    color: inherit;
    font-size: 18px;
    cursor: pointer;
    &:hover {
      background: color-mix(in srgb, var(--md-blue) 12%, transparent);
      color: var(--md-blue);
    }
  }
  .modes {
    gap: 0;
    border: 1px solid var(--line);
    border-radius: 6px;
    button {
      width: auto;
      font: inherit;
      font-size: 12px;
      height: 26px;
      padding: 0 9px;
      color: var(--soft);
    }
    button[aria-pressed='true'] {
      color: var(--accent);
      background: var(--selected);
    }
  }
`;

export const Panes = styled.div`
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  flex: 1 1 auto;
  min-height: 0;
  grid-auto-rows: var(--md-pane, auto);
  [data-compact='true'] > & {
    flex: none;
  }
  > div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-height: 0;
    min-width: 0;
  }
  > div + div {
    border-left: 1px solid var(--line);
  }
  @container (max-width: 560px) {
    grid-template-columns: minmax(0, 1fr);
    --md-height: var(--md-body, clamp(190px, 32vh, 360px));
    > div + div {
      border-left: 0;
    }
  }
  &[data-view='Write'],
  &[data-view='Preview'] {
    grid-template-columns: minmax(0, 1fr);
    > div + div {
      border: none;
    }
  }
  > div[hidden] {
    display: none;
  }
`;

export const Caption = styled.div`
  padding: 6px 14px;
  font-size: 12px;
  font-weight: 600;
  color: var(--md-blue);
  background: var(--md-tint);
  border-block: 1px solid var(--line);
  [data-compact='true'] & {
    padding-block: 4px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    flex-wrap: wrap;
  }
  button {
    background: none;
    border: 0;
    color: inherit;
    cursor: pointer;
    text-decoration: underline;
    font: inherit;
    padding: 0;
  }
`;

export const Source = styled.div`
  min-height: 0;
  min-width: 0;
  .cm-editor {
    height: var(--md-height);
    max-height: var(--md-limit, none);
  }
  .cm-editor .cm-scroller {
    overflow: auto;
    font: var(--editor-size)/1.65 var(--editor);
  }
  .cm-editor .cm-content {
    padding: 12px 10px;
    caret-color: var(--md-blue);
  }
  [data-compact='true'] & {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    .cm-editor .cm-content {
      padding-block: 7px;
      scroll-margin-top: 80px;
    }
  }
`;

export const Preview = styled.div`
  height: var(--md-height);
  max-height: var(--md-limit, none);
  padding: 12px 16px;
  overflow: auto;
  [data-compact='true'] & {
    min-height: 36px;
    padding: 7px 14px;
    scroll-margin-top: 80px;
    > div > :last-child {
      margin-bottom: 0;
    }
  }
`;

export const Render = styled.div`
  ${palette}
  white-space: normal;
  overflow-wrap: anywhere;
  font-size: 14px;
  line-height: 1.55;

  & :is(h1, h2, h3, h4, h5, h6, strong) {
    font-weight: 650;
    color: inherit;
  }
  h1 {
    font-size: 1.45em;
  }
  h2 {
    font-size: 1.22em;
  }
  h3 {
    font-size: 1.1em;
  }
  & :is(h1, h2, h3, h4, h5, h6, p, ul, ol, blockquote, pre, hr) {
    margin: 0 0 0.8em;
  }
  & :is(ul, ol) {
    padding-left: 1.5em;
  }
  li + li {
    margin-top: 0.25em;
  }
  .task-list-item {
    list-style: none;
  }
  a {
    color: var(--md-blue);
  }
  blockquote {
    padding-left: 12px;
    border-left: 3px solid var(--md-blue);
  }
  & :is(code, pre, [data-image]) {
    font-size: 0.92em;
    padding: 2px 4px;
    border-radius: 4px;
    background: var(--md-tint);
  }
  pre {
    padding: 10px;
    overflow: auto;
  }
  pre code {
    background: none;
    padding: 0;
    font-size: inherit;
  }
`;

export const TableScroll = styled.div`
  margin-bottom: 0.8em;
  contain: inline-size;
  overflow-x: auto;
  overflow-wrap: normal;
  table {
    border-collapse: collapse;
  }
  & :is(th, td) {
    padding: 4px 8px;
    border: 1px solid var(--line);
    vertical-align: top;
  }
  th {
    background: var(--md-tint);
  }
  code {
    display: inline-block;
    max-width: 32ch;
    vertical-align: middle;
    /* Keep identifiers in the column's minimum width until they reach the cap. */
    overflow-wrap: break-word;
  }
`;
