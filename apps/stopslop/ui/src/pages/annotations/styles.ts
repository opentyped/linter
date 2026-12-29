import styled from '@emotion/styled';

export const Progress = styled.div`
  position: absolute;
  z-index: 2;
  bottom: 12px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  padding: 8px 14px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--surface);
`;

export const Actions = styled.div`
  display: flex;
  align-items: center;
  gap: 6px;
  > :first-child {
    flex: 1;
    min-width: 0;
  }
`;

export const Bar = styled.div`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px 10px;
  > :first-child {
    margin-right: auto;
  }
`;

export const Panel = styled.section`
  overflow-wrap: anywhere;
  > main {
    padding: 16px 20px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
    min-width: 0;
  }
  .docs-footer {
    padding: 10px 20px;
    border-top: 1px solid var(--line);
    margin-top: auto;
    position: sticky;
    bottom: 0;
    background: var(--surface);
    z-index: 1;
  }
  > [role='alert'] {
    flex-shrink: 0;
  }
  p {
    margin: 0;
    white-space: pre-wrap;
  }
  a {
    color: var(--accent);
    text-decoration: none;
  }
  a:hover {
    text-decoration: underline;
  }
  small {
    color: var(--soft);
    font-size: 12px;
  }
  pre[role='group'] {
    max-height: max(280px, calc(100dvh - 275px));
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: 6px;
  }
  @container (max-width: 850px) {
    > main {
      padding: 12px;
    }
  }
`;

export const Fields = styled.div`
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
  &[data-scope] {
    align-items: start;
    grid-template-columns: 128px minmax(0, 1fr);
  }
  &[data-scope='lines'] {
    grid-template-columns: 128px minmax(0, 1fr) repeat(2, 110px);
  }
  @container (max-width: 920px) {
    grid-template-columns: minmax(0, 1fr);
    &[data-scope] {
      grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    }
  }
  @container (max-width: 550px) {
    &[data-scope] {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      > :nth-child(-n + 2) {
        grid-column: 1 / -1;
      }
    }
  }
`;
