import styled from '@emotion/styled';

export const Modal = styled.dialog`
  width: min(1120px, calc(100vw - 40px));
  height: min(880px, calc(100dvh - 56px));
  max-width: none;
  max-height: none;
  padding: 0;
  margin: auto;
  color: var(--ink);
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: 12px;
  box-shadow: 0 18px 80px #05172b33;
  overflow: hidden;

  &[open] {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
  }
  &::backdrop {
    background: #0a162e66;
  }
  > header {
    display: flex;
    align-items: center;
    border-bottom: 1px solid var(--line);
    padding: 10px 14px 10px 20px;
    gap: 14px;
  }
  h2#stage-name {
    flex: 1;
    font-size: 16px;
    font-weight: 650;
    margin: 0;
    overflow-wrap: anywhere;
  }
  > header span,
  small {
    color: var(--soft);
    font-size: 12px;
  }
  > header span::first-letter {
    text-transform: uppercase;
  }
  @media (max-width: 740px) {
    width: 100%;
    height: 100dvh;
    border: none;
    border-radius: 0;
  }
`;

export const Message = styled.div`
  margin: auto;
  padding: 24px;
  font-size: 14px;
  overflow-wrap: anywhere;
  text-align: center;
`;

const toggle = `
    border: 0;
    color: inherit;
    cursor: pointer;
    font: inherit;
    border-radius: 6px;
    background: transparent;
    &:hover {
      background: var(--plane);
    }
    &[aria-pressed='true'] {
      background: var(--selected);
      color: var(--accent);
    }
`;

export const Body = styled.div`
  display: grid;
  grid-template-columns: 242px minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  > nav button {
    ${toggle}
  }
  @media (max-width: 740px) {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
  }
`;

export const Tasks = styled.nav`
  overflow: auto;
  border-right: 1px solid var(--line);
  padding: 12px;
  button {
    display: grid;
    width: 100%;
    gap: 4px;
    margin-bottom: 4px;
    text-align: left;
    padding: 10px;
    overflow-wrap: anywhere;
  }
  strong {
    font-size: 13px;
    font-weight: 600;
  }
  @media (max-width: 740px) {
    display: flex;
    gap: 6px;
    padding: 6px 10px;
    border-right: none;
    border-bottom: 1px solid var(--line);
    button {
      width: auto;
      min-width: max-content;
      margin: 0;
      padding: 8px;
    }
  }
`;

export const Detail = styled.section`
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  min-height: 0;
  min-width: 0;
`;

export const Toolbar = styled.div`
  display: flex;
  flex-wrap: wrap;
  gap: 6px 12px;
  padding: 8px 18px;
  align-items: center;
  border-bottom: 1px solid var(--line);
  font-size: 12px;
  > span:first-child {
    flex: 1 0 auto;
    color: var(--soft);
  }
  [role='group'] {
    display: flex;
    gap: 3px;
    button {
      ${toggle}
      padding: 6px 9px;
      font-weight: 600;
    }
  }
  @media (max-width: 740px) {
    padding: 8px 12px;
  }
`;

export const Scroll = styled.div`
  min-width: 0;
  overflow: auto;
  padding: clamp(14px, 3vw, 32px);
  overflow-wrap: anywhere;
  line-height: 1.55;
  h1 + p {
    color: var(--soft);
    font-size: 13px;
  }
  h2 {
    padding-top: 8px;
  }
  details {
    border-top: 1px solid var(--line);
    font-size: 14px;
  }
  summary {
    cursor: pointer;
    padding-block: 10px;
    font-weight: 600;
  }
  details[open] {
    padding-bottom: 12px;
  }
  pre {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  > small {
    display: block;
    margin-bottom: 18px;
  }
  > pre {
    margin: 0;
    white-space: pre-wrap;
    font-size: 13px;
    line-height: 1.65;
  }
`;
