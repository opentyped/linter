import styled from "@emotion/styled";

export const Browser = styled.div`
  display: grid;
  grid-template-columns: minmax(200px, 26%) minmax(0, 1fr);
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
  overflow: hidden;
  height: max(390px, calc(100dvh - 205px));
  nav,
  article {
    overflow: auto;
    min-width: 0;
    scrollbar-width: thin;
  }
  nav {
    padding: 8px;
    border-right: 1px solid var(--line);
  }
  article {
    padding: 16px 20px;
    overflow-wrap: anywhere;
  }
  button {
    cursor: pointer;
    font: inherit;
    background: none;
    border: 0;
    color: var(--accent);
    padding: 0;
    text-align: left;
    overflow-wrap: anywhere;
  }
  button:hover {
    text-decoration: underline;
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 8px;
    border-radius: 6px;
    color: var(--ink);
  }
  nav button:hover {
    background: var(--plane);
    text-decoration: none;
  }
  nav button[aria-current="true"] {
    background: var(--selected);
    color: var(--accent);
    font-weight: 600;
  }
  nav small {
    margin-left: auto;
  }
  h4 {
    margin: 16px 0 6px;
    color: var(--soft);
    font-size: 12px;
    font-weight: 600;
  }
  p {
    margin-top: 6px;
  }
  code {
    font-size: 12px;
  }
  .tags {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .tags > * {
    background: var(--plane);
    padding: 3px 7px;
    border-radius: 5px;
    max-width: 100%;
  }
  section {
    border-top: 1px solid var(--line);
    padding: 9px 0;
  }
  section > button {
    margin-bottom: 5px;
  }
  ul {
    list-style: none;
    padding-left: 12px;
    margin: 4px 0;
    border-left: 1px solid var(--line);
  }
  li {
    padding: 3px 0;
  }
  .setting {
    display: flex;
    gap: 5px 9px;
    flex-wrap: wrap;
    align-items: baseline;
  }
  .setting > * {
    min-width: 0;
  }
  .setting small {
    color: var(--ink);
    font-family: ui-monospace, monospace;
  }
  button.line {
    font-size: 12px;
    margin-left: auto;
    color: var(--soft);
  }
  @media (max-width: 760px) {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(100px, 26%) minmax(0, 1fr);
    height: max(465px, calc(100dvh - 235px));
    nav {
      padding: 5px;
      border-right: 0;
      border-bottom: 1px solid var(--line);
    }
    article {
      padding: 12px;
    }
  }
`;
export const Source = styled.pre`
  span[data-selected="true"] {
    background: var(--selected);
    display: inline-block;
    min-width: 100%;
  }
`;
