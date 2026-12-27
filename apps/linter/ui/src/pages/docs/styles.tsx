import styled from "@emotion/styled";

export const DocsPage = styled.div`
  --docs-blue: light-dark(#1759d9, #95bcff);
  --docs-tint: color-mix(in srgb, var(--docs-blue) 10%, var(--surface));
  --docs-border: color-mix(in srgb, var(--docs-blue) 10%, var(--line));
  container-type: inline-size;
  display: flex;
  height: 100%;
  min-height: 480px;
  font-size: 13px;
  color: var(--ink);
  background: var(--surface);
  line-height: 1.45;
  .docs-library {
    flex: 0 0 clamp(222px, 21%, 260px);
    min-width: 0;
    padding: 14px 12px;
    border-right: 1px solid var(--docs-border);
    overflow: auto;
  }
  .docs-library,
  .docs-meta,
  .docs-files {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .docs-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .docs-grow,
  .docs-row input,
  .docs-row select,
  .docs-work,
  .docs-editor,
  .docs-markdown {
    flex: 1;
    min-width: 0;
  }
  .docs-row input,
  .docs-row select {
    padding: 8px 11px;
    border: 1px solid var(--edge, var(--line));
    border-radius: 7px;
    font: inherit;
    color: inherit;
    background: var(--surface);
  }
  .docs-btn,
  .docs-item {
    border: 1px solid transparent;
    background: transparent;
    color: inherit;
    cursor: pointer;
    font: inherit;
    border-radius: 6px;
    padding: 6px 9px;
    text-decoration: none;
  }
  .docs-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--docs-blue);
    flex: none;
  }
  .docs-btn:disabled,
  .docs-item:disabled {
    opacity: 0.48;
    cursor: default;
  }
  .docs-item {
    text-align: left;
    display: block;
    width: 100%;
    overflow-wrap: anywhere;
  }
  .docs-item small,
  .docs-row small,
  .docs-list > small,
  .docs-files small,
  .docs-footer {
    display: block;
    font-size: 12px;
    color: var(--soft);
  }
  .docs-item small,
  .docs-item .docs-grow,
  .docs-bar strong {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .docs-item b,
  .docs-group,
  .docs-bar > span {
    text-transform: capitalize;
  }
  .docs-group {
    color: var(--soft);
    font-weight: 600;
    cursor: pointer;
    padding: 7px 10px;
    border-radius: 6px;
    overflow-wrap: anywhere;
  }
  .docs-list details + details {
    margin-top: 4px;
  }
  .docs-list details:not([open]):has([aria-current="true"]) summary {
    color: var(--docs-blue);
  }
  .docs-group span {
    margin-left: 5px;
    font-weight: 400;
  }
  .docs-group:hover,
  .docs-btn:hover:enabled,
  .docs-item:hover:enabled {
    background: var(--selected);
  }
  .docs-btn[aria-pressed="false"] {
    color: var(--soft);
  }
  .docs-btn[aria-pressed="true"],
  .docs-item[aria-current="true"] {
    background: var(--docs-tint);
    color: var(--docs-blue);
    font-weight: 600;
  }
  .docs-new {
    border-color: color-mix(in srgb, var(--docs-blue) 48%, var(--line));
  }
  .docs-group:focus-visible,
  .docs-btn:focus-visible,
  .docs-item:focus-visible,
  .docs-row select:focus-visible,
  .docs-row input:focus-visible {
    outline: 2px solid var(--docs-blue);
    outline-offset: 1px;
  }
  .docs-work,
  .docs-editor {
    display: flex;
    flex-direction: column;
    overflow: auto;
  }
  .docs-work > p {
    margin: auto;
    padding: 20px;
    color: var(--soft);
  }
  .docs-bar {
    padding: 10px 20px;
    min-height: 54px;
    border-bottom: 1px solid var(--docs-border);
    color: var(--soft);
  }
  .docs-bar strong {
    font-size: 16px;
    font-weight: 600;
    color: var(--ink);
  }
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
    font: 12px var(--mono);
  }
  .docs-browser .docs-row {
    position: sticky;
    top: -6px;
    background: var(--surface);
  }
  .docs-work > [role="alert"],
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
  [data-changed="true"] {
    color: light-dark(#995100, #ffbd76);
    font-size: 12px;
  }
  .docs-work > [role="alert"] {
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
    .docs-bar,
    .docs-footer.docs-row {
      padding-inline: 12px;
    }
    .docs-markdown {
      margin-inline: 12px;
    }
    .docs-files form,
    .docs-bar {
      flex-wrap: wrap;
    }
    .docs-files input {
      flex-basis: 130px;
    }
  }
  @media (max-width: 680px) {
    & {
      flex-direction: column;
    }
    .docs-library {
      flex-basis: 162px;
      border-right: 0;
      border-bottom: 1px solid var(--docs-border);
    }
  }

  .docs-package {
    display: grid;
    gap: 4px;
  }
  .docs-package small {
    color: var(--soft);
    font-size: 12px;
  }
  .docs-package select {
    max-width: 100%;
    text-overflow: ellipsis;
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
    font: 12px var(--mono);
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
