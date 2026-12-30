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

export const TemplateModal = styled.dialog`
  width: min(960px, 94vw);
  max-height: 92dvh;
  padding: 0;
  color: var(--ink);
  background: var(--surface);
  border: 1px solid var(--edge);
  border-radius: 14px;
  box-shadow: 0 18px 70px #0003;
  &::backdrop {
    background: rgb(12 22 42 / 42%);
  }
  form {
    display: flex;
    flex-direction: column;
    max-height: 91dvh;
  }
  h2 {
    margin: 0;
    padding: 18px 22px 12px;
    font-size: 18px;
  }
  main {
    --md-body: clamp(185px, 34dvh, 420px);
    overflow: auto;
    padding: 4px 22px 16px;
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 18px;
    padding: 0;
    margin: 14px 0 0;
    border: none;
    min-width: 0;
  }
  legend {
    font-weight: 600;
    padding: 0 0 5px;
  }
  small {
    color: var(--soft);
    font-size: 12px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow-wrap: anywhere;
  }
  input {
    margin: 0;
    accent-color: var(--docs-blue);
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: end;
    gap: 10px;
    padding: 12px 22px;
    border-top: 1px solid var(--line);
    flex-wrap: wrap;
  }
  [role='alert'] {
    margin-right: auto;
    color: light-dark(#b42318, #ffaaa2);
    overflow-wrap: anywhere;
  }
`;

export const Fields = styled.fieldset`
  && {
    margin: 0 0 16px;
    gap: 12px;
  }
  label {
    flex: 1 1 145px;
    min-width: 0;
    flex-direction: column;
    align-items: stretch;
    font-weight: 600;
  }
  label:has([name='purpose']) {
    flex: 3 1 240px;
  }
  label:has(textarea[name='rules']) {
    flex-basis: 100%;
  }
  label.folders {
    flex-direction: row;
    align-items: center;
    align-self: end;
    padding-block: 8px;
  }
  textarea {
    resize: vertical;
  }
  input,
  select,
  textarea {
    padding: 8px 10px;
    background: transparent;
    color: inherit;
    font: inherit;
    font-weight: 400;
    border: 1px solid var(--edge);
    border-radius: 6px;
    min-width: 0;
  }
  input:focus,
  select:focus,
  textarea:focus {
    outline: 2px solid var(--docs-blue);
  }
`;
