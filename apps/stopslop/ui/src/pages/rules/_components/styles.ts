import styled from '@emotion/styled';

export const Screen = styled.div`
  container-type: inline-size;
  height: 100%;
  min-height: 420px;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: clamp(12px, 1.6vw, 24px);
  overflow-wrap: anywhere;
  & :focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
`;

export const Toolbar = styled.header`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px 10px;
  h2 {
    font-size: 19px;
    letter-spacing: -0.4px;
  }
  > span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--soft);
    font-size: 12px;
  }
  > span svg {
    font-size: 15px;
  }
  .MuiTextField-root {
    flex: 1 1 180px;
    min-width: 0;
    max-width: 360px;
    margin-left: 10px;
    background: var(--surface);
  }
  .MuiTabs-root {
    margin-left: auto;
    border-bottom: 1px solid var(--line);
  }
  .MuiTab-root {
    font-size: 13px;
    min-width: 76px;
    padding: 8px 14px;
  }
  @container (max-width: 780px) {
    .MuiTabs-root {
      flex-basis: 100%;
    }
    .MuiTextField-root {
      max-width: none;
    }
  }
  @container (max-width: 440px) {
    .MuiTextField-root {
      flex-basis: 100%;
      margin: 0;
    }
    .MuiTab-root {
      padding-inline: 8px;
    }
  }
`;

export const Browser = styled.div`
  display: grid;
  flex: 1;
  min-height: 0;
  grid-template-rows: minmax(0, 1fr);
  grid-template-columns: var(--library-width, 260px) minmax(0, 1fr);
  border: 1px solid var(--line);
  border-radius: 9px;
  background: var(--surface);
  overflow: hidden;
  nav,
  article {
    overflow: auto;
    min-width: 0;
    scrollbar-width: thin;
  }
  nav {
    padding: 7px;
    border-right: 1px solid var(--line);
  }
  article {
    container-type: inline-size;
  }
  article > p {
    padding: 16px;
  }
  & :where(button:not(.MuiButton-root)) {
    cursor: pointer;
    font: inherit;
    background: none;
    border: 0;
    color: var(--accent);
    padding: 0;
    text-align: left;
    overflow-wrap: anywhere;
    &:hover {
      text-decoration: underline;
    }
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 6px 9px;
    min-height: 32px;
    border-radius: 6px;
    color: var(--ink);
    &:hover {
      background: var(--plane);
      text-decoration: none;
    }
    &[aria-current='true'] {
      background: var(--selected);
      color: var(--accent);
      font-weight: 600;
    }
  }
  nav small {
    margin-left: auto;
    font-variant-numeric: tabular-nums;
  }
  small,
  nav h4 {
    color: var(--soft);
    font-size: 12px;
  }
  nav h4 {
    border-top: 1px solid var(--line);
    margin: 6px 0 3px;
    padding: 10px 9px 3px;
  }
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
  }
  .summary,
  .settings {
    min-width: 0;
    padding: clamp(12px, 1.7cqi, 22px);
  }
  .summary {
    max-width: 85ch;
  }
  .summary h3 {
    font-size: 17px;
    letter-spacing: -0.2px;
    font-weight: 650;
    line-height: 1.4;
    margin-bottom: 7px;
  }
  .summary > h4,
  .settings > h4 {
    font-weight: 600;
    font-size: 13px;
    margin-bottom: 7px;
  }
  .summary > h4 {
    margin-top: 18px;
  }
  .settings {
    padding-top: 6px;
  }
  .entries {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 480px), 1fr));
    column-gap: 24px;
  }
  .entries > section {
    min-width: 0;
    border-top: 1px solid var(--line);
    padding-block: 10px;
  }
  section > button {
    font-weight: 600;
    margin-bottom: 5px;
  }
  .tags {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .tags > code,
  .tags > button,
  .setting code {
    background: var(--plane);
    padding: 3px 7px;
    border-radius: 5px;
    max-width: 100%;
  }
  .nested {
    list-style: none;
    padding-left: 12px;
    margin: 5px 0 0;
    border-left: 1px solid var(--line);
  }
  .nested li + li {
    margin-top: 5px;
  }
  .setting {
    display: flex;
    gap: 4px 7px;
    flex-wrap: wrap;
    align-items: baseline;
  }
  .setting > * {
    min-width: 0;
  }
  .tags code,
  .setting code {
    font-size: 12px;
    white-space: pre-wrap;
  }
  .setting code {
    padding: 2px 6px;
  }
  button.line {
    font: 12px/1.5 var(--mono);
    margin-left: auto;
    padding: 2px 4px;
    border-radius: 4px;
    color: var(--soft);
    white-space: nowrap;
    &:hover {
      color: var(--accent);
      background: var(--selected);
    }
  }
  .limit,
  .note {
    margin-top: 5px;
    max-width: 80ch;
  }
  .note {
    font-size: 12px;
    color: var(--soft);
    white-space: pre-wrap;
  }
  .reference {
    max-width: 100%;
    overflow-x: auto;
    .note {
      margin-block: 4px 10px;
    }
    > div {
      font-size: 13px;
    }
    details {
      margin-top: 5px;
    }
    summary {
      cursor: pointer;
      width: fit-content;
      color: var(--accent);
      font-weight: 500;
      padding-block: 3px;
    }
    pre {
      overflow: auto;
      max-height: 40vh;
      font: var(--editor-size)/1.55 var(--editor);
      margin: 5px 0 10px;
      padding: 10px;
      border-radius: 6px;
      background: var(--plane);
      white-space: pre-wrap;
    }
  }
  @container (min-width: 760px) {
    .columns {
      grid-template-columns: minmax(0, min(43%, 640px)) minmax(0, 1fr);
      height: 100%;
      grid-template-rows: minmax(0, 1fr);
    }
    .summary,
    .settings {
      overflow: auto;
      scrollbar-width: thin;
      max-width: none;
    }
    .settings {
      padding-top: clamp(12px, 1.7cqi, 22px);
      border-left: 1px solid var(--line);
    }
  }
  @container (max-width: 650px) {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: clamp(94px, 25%, 190px) minmax(0, 1fr);
    nav {
      padding: 5px;
      border-right: 0;
      border-bottom: 1px solid var(--line);
    }
  }
  @media (pointer: coarse) {
    nav button {
      min-height: 42px;
    }
  }
`;

export const Source = styled.pre`
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: 9px;
  padding: 12px;
  flex: 1;
  overflow: auto;
  tab-size: 2;
  line-height: 1.7;
  span {
    display: block;
    width: max-content;
    min-width: 100%;
    &:hover,
    &[data-selected='true'] {
      background: var(--selected);
    }
  }
  i {
    display: inline-block;
    user-select: none;
    color: var(--soft);
    width: 5em;
    text-align: right;
    padding-right: 1.5em;
    font-style: normal;
  }
`;
