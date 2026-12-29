import styled from '@emotion/styled';

export const Screen = styled.div`
  container-type: inline-size;
  height: 100%;
  min-height: 320px;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: clamp(12px, 1.4vw, 24px);
  > span[role='status'] {
    flex: 1;
    min-height: 0;
  }
`;

export const Toolbar = styled.header`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px 20px;
  > div:first-child {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  h2 {
    font-size: 19px;
    letter-spacing: -0.4px;
  }
  span[role='status'] {
    color: var(--soft);
    font-weight: 500;
    font-size: 15px;
    font-variant-numeric: tabular-nums;
  }
  .MuiTextField-root {
    flex: 1 1 200px;
    max-width: 360px;
    min-width: 0;
    border-radius: 7px;
    background: var(--surface);
  }
  small {
    flex: 1 1 250px;
    color: var(--soft);
    font-size: 12px;
    text-align: right;
    overflow-wrap: anywhere;
  }
  @container (max-width: 650px) {
    gap: 8px 12px;
    small {
      order: 1;
      text-align: left;
      flex-basis: 100%;
    }
    .MuiTextField-root {
      max-width: none;
    }
  }
`;

export const Browser = styled.div`
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-rows: minmax(0, 1fr);
  grid-template-columns: minmax(0, 1fr);
  gap: 14px;
  align-items: start;
  &[data-open='true'] {
    grid-template-columns: minmax(0, 42fr) minmax(0, 58fr);
  }
  .results,
  aside {
    min-width: 0;
    max-height: 100%;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--surface);
    scrollbar-width: thin;
    overflow-wrap: anywhere;
  }
  .results > p {
    padding: 16px;
    color: var(--soft);
  }
  .results > button {
    width: 100%;
    border-top: 1px solid var(--line);
    border-radius: 0;
    min-height: 40px;
  }
  @container (max-width: 740px) {
    &[data-open='true'] {
      grid-template-columns: minmax(0, 1fr);
      .results {
        display: none;
      }
    }
  }
`;

export const Inspector = styled.aside`
  padding: 14px clamp(14px, 1.4cqi, 24px) 18px;
  line-height: 1.55;
  &:focus-visible,
  & :focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
  header,
  .references {
    display: flex;
    align-items: center;
    gap: 6px 12px;
  }
  header {
    justify-content: space-between;
    align-items: flex-start;
  }
  h3 {
    font-size: 16px;
    letter-spacing: -0.2px;
    font-weight: 650;
    white-space: pre-wrap;
  }
  h4 {
    font-size: 13px;
    font-weight: 600;
  }
  .references {
    flex-wrap: wrap;
    margin-top: 6px;
    font-size: 12px;
  }
  .references > span {
    color: var(--soft);
    padding-left: 9px;
    border-left: 2px solid var(--critical);
  }
  a:not(.MuiButton-root) {
    color: var(--accent);
    text-decoration: none;
  }
  a:hover {
    text-decoration: underline;
  }
  p {
    margin-top: 4px;
    white-space: pre-wrap;
  }
  .examples,
  .setting {
    display: block;
    font: 12px/1.6 var(--mono);
    padding: 9px 12px;
    margin-top: 10px;
    background: var(--plane);
    border-radius: 5px;
  }
  section {
    border-top: 1px solid var(--line);
    margin-top: 14px;
    padding-top: 12px;
  }
  section .references {
    margin-top: 0;
  }
  pre {
    margin-top: 6px;
    border-radius: 5px;
  }
  ul {
    list-style: none;
    padding: 0;
    margin-top: 6px;
  }
  li a {
    display: block;
    padding: 5px 0;
    font: 12px/1.5 var(--mono);
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  li mark {
    background: var(--selected);
    color: inherit;
  }
`;
