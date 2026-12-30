import styled from '@emotion/styled';

export const Board = styled.section`
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 390px;
  background: var(--surface);
  container-type: inline-size;
  > p {
    text-align: center;
    color: var(--soft);
    padding: 48px 16px;
  }
  > [role='alert'] {
    margin: 12px;
  }
`;

export const Tools = styled.header`
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 12px 8px 16px;
  h2 {
    font-size: 16px;
    font-weight: 650;
  }
  span {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--soft);
    font-size: 12px;
    margin-left: 6px;
  }
  span::before {
    content: '';
    background: var(--soft);
    border-radius: 50%;
    width: 7px;
    height: 7px;
  }
  [data-live='true']::before {
    background: light-dark(#148352, #63c997);
  }
  button:nth-last-child(2) {
    margin-left: auto;
  }
`;

export const Grid = styled.div`
  overflow: auto;
  flex: 1;
  min-height: 0;
  scrollbar-width: thin;
  table {
    border-spacing: 0;
    width: 100%;
    table-layout: fixed;
    text-align: left;
  }
  th,
  td {
    border-bottom: 1px solid var(--line);
    padding: 8px 12px;
    overflow-wrap: anywhere;
  }
  th {
    position: sticky;
    top: 0;
    background: var(--plane);
    font-size: 12px;
    font-weight: 600;
    color: var(--soft);
    border-top: 1px solid var(--line);
  }
  th:first-child {
    width: 190px;
  }
  th:nth-child(2) {
    width: 82px;
  }
  th:nth-child(3) {
    width: 16%;
  }
  th:nth-child(4) {
    width: 22%;
  }
  tr:hover {
    background: var(--plane);
  }
  time,
  code {
    font-variant-numeric: tabular-nums;
    color: var(--soft);
    font-size: 12px;
  }
  button {
    background: var(--plane);
    border: 1px solid var(--line);
    padding: 3px 7px;
    font: 12px/1.45 var(--mono);
    color: var(--ink);
    text-align: left;
    border-radius: 5px;
    cursor: pointer;
    margin: 2px 4px 2px 0;
    max-width: 100%;
    overflow-wrap: anywhere;
    &:hover {
      background: var(--selected);
    }
    &:focus-visible {
      outline: 2px solid var(--focus);
    }
  }
  [data-level] {
    border: none;
    text-transform: uppercase;
    font-weight: 600;
    color: var(--soft);
  }
  [data-level='error'] {
    color: light-dark(#b32920, #ff988c);
    background: light-dark(#fcebea, #48262a);
  }
  [data-level='warn'] {
    color: light-dark(#885000, #ffc055);
    background: light-dark(#fff3d4, #403018);
  }
  [data-level='info'] {
    color: var(--accent);
    background: var(--selected);
  }
  button.summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    width: 100%;
    margin: 0;
    font: inherit;
    border: none;
    background: none;
    &:hover {
      color: var(--accent);
    }
    svg {
      color: var(--soft);
    }
    &[aria-expanded='true'] svg {
      transform: rotate(180deg);
    }
  }
  .fields {
    padding: 10px 16px;
    background: var(--plane);
    code {
      margin-right: 10px;
    }
    button {
      background: var(--surface);
    }
    button:hover {
      color: var(--accent);
    }
  }
  @container (max-width: 860px) {
    table,
    tbody {
      display: block;
    }
    thead {
      position: absolute;
      clip-path: inset(50%);
    }
    tr {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 4px 8px;
      padding: 9px 12px;
      border-top: 1px solid var(--line);
    }
    td {
      padding: 0;
      border: 0;
      max-width: 100%;
    }
    td:last-child,
    .fields {
      width: 100%;
    }
    .fields {
      padding: 4px;
      background: none;
    }
    button.summary {
      padding: 4px 0;
    }
  }
`;
