import styled from '@emotion/styled';

export const Board = styled.div`
  display: grid;
  padding: clamp(12px, 1.4vw, 24px);
  gap: 16px;
  grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
  align-items: start;
  @media (max-width: 1080px) {
    grid-template-columns: minmax(0, 1fr);
  }
`;

export const Panel = styled.section`
  min-width: 0;
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: 10px;
  overflow: clip;
  > p {
    padding: 18px 16px;
    color: var(--soft);
  }
  > [role='alert'] {
    margin: 12px;
  }
`;

export const Header = styled.header`
  display: flex;
  gap: 8px;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  min-height: 54px;
  padding: 8px 12px 8px 16px;
  border-bottom: 1px solid var(--line);
  h2 {
    font-size: 16px;
    letter-spacing: -0.02em;
    font-weight: 650;
    span {
      margin-inline-start: 4px;
      color: var(--soft);
      font-size: 14px;
      font-variant-numeric: tabular-nums;
      font-weight: 500;
    }
  }
`;

export const Summary = styled.details`
  color: var(--soft);
  border-bottom: 1px solid var(--line);
  padding: 8px 16px;
  font-size: 12px;
  line-height: 1.65;
  summary {
    cursor: pointer;
    width: fit-content;
    font-weight: 500;
  }
`;

export const Events = styled.ol`
  padding: 0;
  list-style: none;
  container-type: inline-size;
  max-height: calc(100dvh - 116px);
  overflow-y: auto;
  font-variant-numeric: tabular-nums;
  li {
    display: grid;
    align-items: center;
    grid-template-columns: 19px minmax(0, 1fr) 42px minmax(60px, auto) auto;
    gap: 2px 12px;
    min-height: 56px;
    padding: 9px 16px;
    border-bottom: 1px solid var(--line);
  }
  li:last-child {
    border-bottom: none;
  }
  svg {
    font-size: 18px;
    color: light-dark(#148352, #63c997);
  }
  [data-error='true'] svg,
  strong {
    color: light-dark(#bb3025, #ff988c);
  }
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
    overflow-wrap: anywhere;
  }
  b {
    font-size: 13px;
    font-weight: 600;
  }
  a {
    color: var(--accent);
    text-decoration: none;
    &:hover {
      text-decoration: underline;
    }
  }
  strong {
    font-weight: 500;
  }
  small,
  span,
  time {
    font-size: 12px;
    color: var(--soft);
  }
  small {
    font-weight: 600;
  }
  span {
    text-align: end;
  }
  @container (max-width: 490px) {
    li {
      grid-template-columns: 18px 1fr auto auto;
      column-gap: 8px;
      padding-inline: 12px;
    }
    div {
      grid-column: 2 / -1;
    }
    small {
      grid-column: 2;
    }
  }
`;
