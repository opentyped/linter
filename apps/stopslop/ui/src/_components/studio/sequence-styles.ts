import styled from '@emotion/styled';

export const Layout = styled.div`
  container-type: inline-size;
  position: relative;
  display: flex;
  flex: 1;
  min-height: 340px;
  min-width: 0;
  border-top: 1px solid var(--line);
`;

export const List = styled.section`
  container-type: inline-size;
  flex: 1;
  min-width: 0;
  overflow: auto;
  scroll-padding-top: 18px;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  background: var(--surface);
  color: var(--ink);
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  & :where(button:not(.MuiButton-root)) {
    display: flex;
    align-items: center;
    gap: 6px;
    font: inherit;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    text-align: left;
    cursor: pointer;
    & svg {
      font-size: 16px;
      flex-shrink: 0;
    }
  }
  && button:not(.MuiButton-root) {
    white-space: normal;
    &:focus-visible {
      outline: 2px solid var(--focus);
      outline-offset: 1px;
    }
  }
  @container (max-width:760px) {
    &:has(+ section) {
      visibility: hidden;
    }
  }
`;

export const Steps = styled.ol`
  box-sizing: border-box;
  width: min(100%, 1270px);
  min-width: 0;
  && {
    padding: 16px clamp(16px, 2cqi, 32px) 28px;
  }
  > li:last-child {
    margin-left: 36px;
  }
  @container (max-width:650px) {
    && {
      padding: 16px 14px;
    }
    > li:last-child {
      margin: 0;
    }
  }
`;

export const Index = styled.nav`
  position: sticky;
  top: 0;
  flex: 0 0 246px;
  padding: 26px 20px 20px 0;
  max-height: 100%;
  overflow: auto;
  strong {
    display: block;
    padding: 0 8px 10px;
    font-size: 13px;
  }
  button {
    width: 100%;
    padding: 7px 8px;
    color: var(--soft);
    font-size: 13px;
    gap: 12px;
    &:hover,
    &:focus-visible {
      background: var(--selected);
      color: var(--accent);
    }
    span {
      font-size: 11px;
      font-variant-numeric: tabular-nums;
    }
  }
  @container (max-width:1350px) {
    display: none;
  }
`;

export const Row = styled.li`
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 6px;
  padding: 0 0 16px 36px;
  outline: none;
  &:not(:nth-last-child(2))::before {
    content: '';
    position: absolute;
    inset: 28px auto 4px 12px;
    width: 1px;
    background: var(--line);
  }
  &[data-selected='true'] h3,
  &:focus-visible h3 {
    color: var(--accent);
  }
  @container (max-width:650px) {
    padding: 0 0 18px;
    &::before {
      display: none;
    }
  }
`;

export const Number = styled.span`
  position: absolute;
  width: 25px;
  height: 25px;
  background: var(--selected);
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-variant-numeric: tabular-nums;
  font-size: 12px;
  font-weight: 650;
  color: var(--accent);
  [data-selected='true'] > &,
  :focus > & {
    background: var(--accent);
    color: var(--surface);
  }
`;

export const Header = styled.header`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 2px 12px;
  overflow-wrap: anywhere;
  p {
    margin: 0;
    flex-basis: 100%;
    color: var(--soft);
    line-height: 1.4;
    font-size: 13px;
  }
  @container (max-width:800px) {
    gap: 4px;
  }
`;

export const Title = styled.div`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px 8px;
  h3 {
    font-size: 16px;
    margin: 0;
    font-weight: 650;
    line-height: 1.4;
    letter-spacing: -0.24px;
  }
  code,
  small {
    color: var(--soft);
    background: var(--plane);
    font-size: 12px;
    font-weight: 400;
    line-height: 1.5;
    padding: 1px 5px;
    border-radius: 4px;
  }
  @container (max-width:650px) {
    padding-left: 34px;
  }
`;

export const Context = styled.span`
  display: inline-flex;
  align-items: center;
  gap: 4px;
  color: var(--soft);
  font-size: 12px;
  svg {
    font-size: 15px;
  }
`;

export const Controls = styled.div`
  display: flex;
  margin-left: auto;
  gap: 2px;
  align-items: center;
  button {
    color: var(--soft);
    font-size: 13px;
    font-weight: 500;
    padding: 4px 7px;
    min-height: 26px;
    &:hover,
    &[aria-expanded='true'],
    &:focus-visible {
      background: var(--selected);
      color: var(--accent);
    }
    b {
      font-size: 11px;
      font-weight: 600;
      font-variant-numeric: tabular-nums;
      padding: 0 5px;
      background: var(--plane);
      border-radius: 5px;
      line-height: 18px;
    }
    &[aria-expanded='true'] svg:last-child {
      transform: rotate(180deg);
    }
  }
  @container (max-width:800px) {
    order: 2;
    margin-left: -6px;
    button {
      padding: 6px;
      min-height: 34px;
    }
  }
  @container (max-width:350px) {
    gap: 1px;
    span {
      display: none;
    }
    button {
      padding: 5px 4px;
    }
  }
`;

export const Groups = styled.div`
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
`;

export const Group = styled.div`
  --tone: var(--accent);
  &[data-context='blind'] {
    --tone: light-dark(#7052ba, #b7a3ff);
  }
  &[data-context='report'] {
    --tone: light-dark(#08776a, #6bd5c5);
  }
  min-width: 0;
  max-width: 100%;
  border: 1px solid var(--line);
  border-radius: 7px;
  padding: 4px 6px;
  overflow-wrap: anywhere;
  &[data-active='true'] {
    border-color: var(--accent);
  }
  > button:first-of-type {
    width: 100%;
    justify-content: space-between;
    padding: 2px 2px 3px;
    &:hover b,
    &:focus-visible b {
      color: var(--accent);
    }
    b {
      font-weight: 620;
      font-size: 13px;
    }
  }
  ol {
    text-wrap: balance;
    line-height: 0;
    min-width: 0;
  }
  li {
    display: inline-block;
    max-width: 100%;
    vertical-align: top;
    padding: 2px;
  }
  li button {
    padding: 3px 5px;
    gap: 4px;
    font-size: 13px;
    font-weight: 500;
    line-height: 1.4;
    background: color-mix(in srgb, var(--tone) 8%, var(--surface));
    color: var(--tone);
    max-width: 100%;
    &:hover,
    &:focus-visible {
      background: color-mix(in srgb, var(--tone) 15%, var(--surface));
    }
    span,
    small {
      font-size: 11px;
      font-weight: 500;
      opacity: 0.85;
    }
  }
  @container (min-width:380px) {
    &:only-child {
      display: flex;
      align-items: center;
      gap: 8px;
      > button:first-of-type {
        width: auto;
        flex-shrink: 0;
        max-width: 30%;
        padding: 0 8px 0 2px;
        border-right: 1px solid var(--line);
        border-radius: 0;
      }
    }
  }
  @container (min-width:651px) {
    &:not(:only-child):has(li:nth-child(2)) {
      flex: 1 1 360px;
      max-width: max-content;
    }
  }
  @container (max-width:650px) {
    width: 100%;
    li button {
      min-height: 30px;
    }
  }
`;
