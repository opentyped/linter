import styled from '@emotion/styled';

export const Page = styled.main`
  --verb: light-dark(#6742b8, #c3adff);
  --warn: light-dark(#975100, #ffc579);
  --negative: light-dark(#ad3137, #ff9a97);
  display: grid;
  height: 100%;
  grid-template-rows: auto minmax(0, 1fr);
  grid-template-columns: minmax(0, 1fr);
  container-type: inline-size;
  overflow-wrap: anywhere;
  :is(a, button, summary):focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
  .drawing {
    display: flex;
  }
  .MuiLinearProgress-root {
    height: 2px;
    margin-bottom: -2px;
  }
`;

export const Header = styled.header`
  background: var(--surface);
  border-bottom: 1px solid var(--line);
  padding: 5px 12px;
  display: flex;
  align-items: center;
  gap: 6px;
  .graphs,
  nav {
    display: flex;
    align-items: center;
    gap: 3px;
  }
  .graphs {
    min-width: 0;
    > button {
      flex: none;
      min-width: 0;
    }
  }
  nav {
    margin-left: auto;
  }
  @container (max-width: 850px) {
    padding-inline: 6px;
    .graphs > button,
    nav button {
      padding: 6px;
      min-width: 0;
      .MuiButton-startIcon {
        margin: 0;
      }
      > span:not(.MuiButton-startIcon) {
        display: none;
      }
    }
  }
  @container (max-width: 490px) {
    flex-wrap: wrap;
    gap: 0;
    .graphs {
      max-width: 100%;
    }
  }
`;

export const Start = styled.section`
  display: grid;
  place-content: center;
  justify-items: center;
  gap: 10px;
  padding: 18px;
  text-align: center;
  a {
    color: var(--accent);
  }
  color: var(--soft);
  > svg {
    font-size: 28px;
    color: var(--accent);
  }
  code {
    font-size: 12px;
  }
`;

export const Workspace = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  &:has(aside) {
    grid-template-columns: minmax(0, 1fr) clamp(294px, 30%, 382px);
    @container (max-width: 730px) {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 1.25fr) minmax(0, 1fr);
    }
  }
`;

export const Panel = styled.aside`
  min-width: 0;
  overflow: auto;
  scrollbar-width: thin;
  background: var(--surface);
  border-left: 1px solid var(--line);
  @container (max-width: 730px) {
    border-top: 1px solid var(--line);
    border-left: 0;
  }
  > header {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 10px 12px 0 16px;
  }
  > p {
    padding: 16px;
    color: var(--soft);
  }
  > button {
    margin: 0 10px 10px;
  }
  .identity {
    margin-left: auto;
    text-align: end;
    code {
      display: block;
      font-size: 11px;
      margin-top: 8px;
      user-select: all;
    }
  }
  summary {
    font-size: 12px;
    color: var(--soft);
    cursor: pointer;
  }
  h2 {
    font-size: 17px;
    line-height: 1.35;
    letter-spacing: -0.3px;
  }
  .sentence {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 4px 6px;
    a:first-of-type,
    a:last-of-type {
      color: var(--ink);
    }
    a:nth-of-type(2) {
      color: var(--verb);
    }
    svg {
      font-size: 15px;
      color: var(--soft);
    }
  }
  .members {
    display: grid;
    gap: 2px;
    max-height: 164px;
    overflow-y: auto;
    scrollbar-width: thin;
    a {
      padding: 7px 9px;
      border-radius: 6px;
    }
    a[aria-current] {
      background: var(--selected);
    }
    small {
      display: block;
    }
  }
`;

export const Tag = styled.span`
  color: light-dark(#146c54, #78d5ba);
  padding: 3px 8px;
  border-radius: 6px;
  background: color-mix(in srgb, currentColor 9%, transparent);
  font-size: 11px;
  font-weight: 650;
  &[data-tone='proposal'] {
    color: var(--warn);
  }
  &[data-tone='negative'],
  &[data-tone='prohibited'] {
    color: var(--negative);
  }
`;
