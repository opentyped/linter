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
  .docs-options {
    padding: 6px;
    border: 1px solid var(--docs-border);
    border-radius: 7px;
    overflow: auto;
    max-height: 230px;
    flex: none;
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
  }
  .docs-meta p {
    overflow-wrap: anywhere;
  }
  .docs-meta {
    flex: none;
  }
  .docs-warning {
    display: flex;
    gap: 9px;
    align-items: flex-start;
    border-radius: 6px;
    border: 1px solid var(--line);
    background: var(--plane);
    line-height: 20px;
    max-height: 152px;
    margin-bottom: 10px;
    color: var(--ink);
    font-size: 13px;
    svg {
      color: light-dark(#a05a00, #ffbd76);
    }
    div {
      min-width: 0;
      flex: 1;
    }
    a,
    summary {
      color: var(--docs-blue);
      cursor: pointer;
      font-weight: 500;
    }
    a {
      margin-left: 6px;
      white-space: nowrap;
    }
    summary {
      width: fit-content;
    }
    span + details {
      margin-top: 3px;
    }
    code {
      display: block;
      color: var(--soft);
      font-size: 12px;
      line-height: 1.75;
    }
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
