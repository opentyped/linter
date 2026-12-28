import styled from '@emotion/styled';

import { LibraryFrame } from '@/_components/library';

export const DocsPage = styled(LibraryFrame)`
  .docs-save {
    background: light-dark(#1957cd, #9ac1ff);
    color: light-dark(white, #102145);
    padding-inline: 14px;
  }
  .docs-save:hover:enabled,
  a.docs-save:hover {
    background: light-dark(#1344a7, #b9d4ff);
  }
  .docs-save:disabled {
    color: var(--accent);
    background: var(--line);
  }
  .docs-meta {
    min-width: 0;
    padding: 16px 20px 10px;
    border: 0;
  }
  .docs-browser,
  .docs-options {
    padding: 6px;
    border: 1px solid var(--docs-border);
    border-radius: 7px;
    overflow: auto;
    max-height: 230px;
    flex: none;
  }
  .docs-browser {
    font-size: 12px;
  }
  .docs-browser .docs-row {
    position: sticky;
    top: -6px;
    background: var(--surface);
  }
  .docs-work > [role='alert'],
  .docs-warning,
  .docs-conflict {
    padding: 9px 12px;
    overflow-wrap: anywhere;
    background: var(--plane);
    font-size: 12px;
    max-height: 160px;
    overflow: auto;
    flex: none;
  }
  .docs-warning,
  [data-changed='true'] {
    color: light-dark(#995100, #ffbd76);
    font-size: 12px;
  }
  .docs-work > [role='alert'] {
    color: var(--critical);
  }
  .docs-conflict summary {
    cursor: pointer;
    color: var(--docs-blue);
  }
  .docs-conflict pre {
    white-space: pre-wrap;
    margin-block: 8px;
  }
  .docs-markdown {
    margin: 0 20px 12px;
    min-height: 280px;

    --md-fill: 100%;
    --md-pane: 1fr;
    --md-body: 100%;
  }
  .docs-article {
    width: min(100%, 86ch);
    margin: 8px auto;
    padding: 0 20px 30px;
  }
  .docs-meta:empty {
    display: none;
  }
  .docs-meta > .docs-row > span {
    flex: none;
    color: var(--soft);
  }
  .docs-footer.docs-row {
    display: flex;
    padding: 9px 20px 14px;
  }
  @container (max-width: 850px) {
    .docs-markdown {
      min-height: 480px;
    }
    .docs-meta,
    .docs-footer.docs-row {
      padding-inline: 12px;
    }
    .docs-markdown {
      margin-inline: 12px;
    }
    .docs-files form {
      flex-wrap: wrap;
    }
    .docs-files input {
      flex-basis: 130px;
    }
  }
  .docs-meta p {
    overflow-wrap: anywhere;
  }
  .docs-meta {
    flex: none;
  }
  .docs-browser code {
    overflow-wrap: anywhere;
  }
  .docs-warning {
    max-height: 120px;
  }
`;

export const Chips = styled.div`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px;
  overflow: auto;
  max-height: 108px;
  &:empty {
    display: none;
  }
  & > * {
    font-size: 12px;
    overflow-wrap: anywhere;
    max-width: 100%;
    background: var(--plane);
    color: inherit;
    padding: 5px 8px;
  }
  & span {
    min-width: 0;
  }
`;

export const Workspace = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: auto minmax(0, 1fr);
  height: 100%;
  min-width: 0;
  > header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-right: 10px;
    background: var(--surface);
    border-bottom: 1px solid var(--line);
  }
  .MuiTabs-root {
    flex: 1;
    min-width: 0;
  }
  @media (max-width: 680px) {
    > header {
      gap: 0;
      padding-inline: 2px;
    }
    .MuiTab-root {
      min-width: 0;
      padding-inline: 6px;
      font-size: 12px;
    }
    .MuiTabs-scrollButtons {
      width: 22px;
    }
  }
  > [role='tabpanel'] {
    min-height: 0;
    min-width: 0;
    overflow: auto;
  }
  > [role='tabpanel'][hidden] {
    display: none;
  }
  &[data-list='hidden'] .docs-library {
    display: none;
  }
`;
