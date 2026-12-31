import styled from '@emotion/styled';

export const Legend = styled.div`
  white-space: nowrap;
  i {
    width: 18px;
    border-top: 2px solid var(--accent);
    &:last-of-type {
      margin-left: 6px;
      border-top: 2px dashed var(--dashed-link);
    }
  }
`;

export const Board = styled.div`
  position: relative;
  height: 100%;
  > svg {
    position: absolute;
    inset: 0;
  }
  g {
    cursor: pointer;
    fill: none;
    color: var(--accent);
    outline: none;
    .line {
      stroke: currentColor;
      stroke-width: 1.55;
      opacity: 0.58;
    }
    &[data-runtime='false'] {
      color: var(--dashed-link);
      .line {
        stroke-dasharray: 6 4;
      }
    }
    &[data-shortcut='true'] .line {
      opacity: 0.31;
      stroke-width: 1.35;
    }
    &[data-active='true'] .line {
      opacity: 1;
      stroke-width: 2.4;
    }
  }
  &[data-highlight='true'] {
    g[data-active='false'] .line {
      opacity: 0.13;
    }
    section[data-active='false'] {
      opacity: 0.68;
    }
    section[data-active='true'] {
      border-color: var(--accent);
    }
  }
  section {
    position: absolute;
    transform: translate(-50%, -50%);
    border: 1.5px solid var(--control-hover-border);
    border-radius: 11px;
    background: var(--surface);
    box-shadow: var(--control-shadow);
    &:hover,
    &:focus-within {
      border-color: var(--accent);
    }
  }
  button {
    cursor: pointer;
    border: 0;
    background: none;
    font: inherit;
    color: inherit;
    text-align: left;
  }
  .heading {
    height: 34px;
    padding: 0 10px;
    display: flex;
    align-items: center;
    width: 100%;
    font-size: 15px;
    border-radius: 9px;
    gap: 6px;
    strong {
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
      font-weight: 650;
      letter-spacing: -0.02em;
    }
    svg {
      font-size: 16px;
      color: var(--soft);
    }
    svg:first-of-type {
      color: var(--accent);
    }
    small {
      font-size: 11.5px;
      min-width: 0;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
      color: var(--soft);
      margin-left: auto;
    }
    &:hover {
      color: var(--accent);
    }
  }
  .members {
    display: flex;
    gap: 6px;
    padding: 0 9px;
    button {
      flex: auto;
      min-width: 0;
      text-align: center;
      padding: 0 5px;
      height: 26px;
      border: 1px solid var(--line);
      background: var(--plane);
      border-radius: 5px;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
      font-size: 12px;
      &[data-kind='Package'] {
        font: 550 12px var(--mono);
      }
      &[data-kind='Resource'] {
        color: var(--dashed-link);
      }
      &.more {
        color: var(--soft);
      }
      &:hover,
      &:focus-visible,
      &[data-related='true'] {
        color: var(--accent);
        border-color: var(--accent);
        background: var(--selected);
      }
    }
  }
  &[data-compact='true'] .heading {
    height: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 16px;
    gap: 2px;
    align-content: center;
    svg:first-of-type {
      display: none;
    }
    svg:last-of-type {
      grid-row: 1/3;
      grid-column: 2;
    }
    small {
      margin: 0;
    }
  }
`;

export const Index = styled.div`
  padding: 12px;
  color: var(--ink);
  overflow-wrap: anywhere;
  h2,
  p {
    margin: 0 6px 6px;
  }
  h3 {
    font-size: 12px;
    text-transform: capitalize;
    margin: 10px 6px 4px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
    span {
      color: var(--soft);
      margin-left: 3px;
      font-weight: 450;
    }
  }
  p,
  small {
    font-size: 12px;
    line-height: 1.45;
    color: var(--soft);
    display: block;
  }
  & button,
  a {
    display: block;
    padding: 7px 6px;
    font: inherit;
    font-size: 13px;
    text-align: left;
    border-radius: 5px;
    text-decoration: none;
    color: inherit;
    cursor: pointer;
    background: none;
    border: none;
    &:hover {
      background: var(--control-hover);
    }
    svg {
      font-size: 14px;
      vertical-align: middle;
      color: var(--soft);
    }
  }
  button {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .packages {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin: 6px;
    a {
      border: 1px solid var(--line);
      padding: 4px 7px;
      font: 550 12px var(--mono);
      &:hover {
        color: var(--accent);
        border-color: var(--accent);
      }
    }
  }
  h2 + p + a {
    color: var(--accent);
    font-weight: 550;
    svg {
      color: inherit;
    }
  }
`;
