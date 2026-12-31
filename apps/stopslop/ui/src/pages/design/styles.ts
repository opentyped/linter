import styled from '@emotion/styled';

export const Page = styled.main`
  --dashed-link: light-dark(#08786c, #6bd8c5);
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
  .pan {
    container-type: inline-size;
  }
  .drawing {
    display: flex;
    marker {
      fill: currentColor;
    }
  }
  .MuiLinearProgress-root {
    height: 2px;
    margin-bottom: -2px;
  }
`;

export const Header = styled.header`
  background: var(--surface);
  > div,
  .purpose,
  .metadata nav {
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
  }
  > div {
    border-bottom: 1px solid var(--line);
    padding-inline: 8px;
    justify-content: space-between;
    min-height: 38px;
  }
  h2 {
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.2px;
  }
  .metadata {
    padding: 5px 12px;
    gap: 8px;
  }
  .purpose {
    flex: 1;
    h2 {
      max-height: 4.5em;
      overflow: auto;
      scrollbar-width: thin;
    }
  }
  .metadata > a {
    max-width: 34%;
    white-space: normal;
    line-height: 1.25;
  }
  .metadata nav {
    flex: none;
    gap: 2px;
    white-space: nowrap;
    border-left: 1px solid var(--line);
    padding-left: 6px;
  }
  .revisions {
    gap: 4px;
    .MuiButton-icon {
      margin: 0;
    }
  }
  .revision-name {
    max-width: min(22vw, 130px);
    overflow: hidden;
    text-overflow: ellipsis;
  }
  @container (max-width: 1100px) {
    .metadata nav :is(a, button) {
      padding: 6px;
      min-width: 0;
      .MuiButton-startIcon {
        margin: 0;
      }
      > span:not(.MuiButton-startIcon, .revision-name) {
        display: none;
      }
    }
  }
  @container (max-width: 720px) {
    .metadata {
      flex-wrap: wrap;
      gap: 2px 6px;
      padding: 4px 8px;
    }
    h2 {
      font-size: 14px;
    }
    .metadata nav {
      width: 100%;
      flex-wrap: wrap;
      padding: 0;
      border: none;
      justify-content: flex-end;
    }
    .metadata nav .revisions {
      margin-right: auto;
      .revision-label,
      .MuiButton-endIcon {
        display: inline-flex;
      }
    }
  }
`;

export const Start = styled.section`
  display: grid;
  place-content: safe center;
  justify-items: center;
  gap: 12px;
  padding: 20px;
  text-align: center;
  color: var(--soft);
  overflow: auto;
  > svg {
    font-size: 32px;
    color: var(--accent);
  }
  h2 {
    color: var(--ink);
    font-size: 17px;
    font-weight: 600;
    line-height: 1.35;
  }
  p {
    max-width: 42ch;
    line-height: 1.6;
  }
  a:not(.MuiButton-root) {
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
