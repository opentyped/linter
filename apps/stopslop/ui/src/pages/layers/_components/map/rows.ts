import styled from '@emotion/styled';

export const Diagram = styled.section`
  --rail: color-mix(in srgb, var(--soft) 32%, var(--plane));
  --uses: light-dark(#087463, #65d8bc);
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  container-type: inline-size;
  .empty {
    display: grid;
    place-content: center;
    height: 100%;
    text-align: center;
    color: var(--soft);
  }
  nav,
  header,
  .ladder {
    width: min(100%, 1500px);
    padding-inline: clamp(12px, 3cqi, 44px);
    margin-inline: auto;
  }
  nav {
    display: flex;
    flex: none;
    align-items: center;
    overflow-x: auto;
    font-weight: 550;
    scrollbar-width: thin;
    > * {
      flex: none;
      max-width: 70%;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    button {
      background: none;
      border: 0;
      font: inherit;
      color: var(--accent);
      cursor: pointer;
      min-height: 38px;
      &:hover {
        text-decoration: underline;
      }
    }
    > * + *::before {
      content: '›';
      padding-inline: 8px;
      color: var(--soft);
    }
  }
  header {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 44px;
    color: var(--soft);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    strong {
      color: var(--ink);
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    span {
      display: flex;
      gap: 4px;
      align-items: center;
      flex: none;
    }
    .hint,
    button {
      margin-left: auto;
    }
  }
  .upward {
    color: light-dark(#b63632, #ff9990);
  }
  .cycle {
    color: light-dark(#88530e, #ffc065);
  }
  svg {
    width: 15px;
    height: 15px;
    flex: none;
  }
  .ranks {
    overflow: auto;
    overscroll-behavior: contain;
    scrollbar-gutter: stable;
    padding-block: 4px 20px;
  }
  .ladder {
    --label: 98px;
    --diameter: 26px;
    --branch: 18px;
    --axis: calc(var(--label) + var(--diameter) / 2);
  }
  section {
    display: grid;
    grid-template-columns: var(--label) var(--diameter) minmax(0, 1fr);
    align-items: center;
    position: relative;
    padding-block: 7px;
    &::before {
      content: '';
      position: absolute;
      left: var(--axis);
      top: 0;
      bottom: 0;
      border-left: 1px solid var(--rail);
    }
    &:first-of-type::before {
      top: 50%;
    }
    &:last-of-type::before {
      bottom: 50%;
    }
    &:has(h2):not(:first-of-type) {
      border-top: 1px solid var(--line);
      margin-top: 8px;
      &::before {
        top: -9px;
      }
    }
  }
  h2 {
    color: var(--soft);
    font-size: 12px;
    text-transform: capitalize;
    font-weight: 600;
    margin-right: 12px;
    text-align: right;
  }
  .rank {
    position: relative;
    grid-column: 2;
    display: grid;
    place-items: center;
    height: var(--diameter);
    border-radius: 50%;
    background: var(--plane);
    border: 1px solid var(--rail);
    color: var(--soft);
    font-size: 11px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    &::after {
      content: '';
      position: absolute;
      left: calc(100% + 1px);
      width: var(--branch);
      top: 50%;
      border-bottom: 1px solid var(--rail);
    }
  }
  .units {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-left: var(--branch);
  }
  .unit {
    display: flex;
    flex: 1 1 135px;
    min-width: 0;
    &:has(.open) {
      flex-basis: 185px;
      .trace {
        border-radius: 7px 0 0 7px;
      }
    }
  }
  .open {
    padding-inline: 9px;
    border: 1px solid var(--line);
    border-left: none;
    border-radius: 0 7px 7px 0;
    background: var(--surface);
    font: inherit;
    font-size: 12px;
    font-weight: 550;
    color: var(--accent);
    cursor: pointer;
    &:hover {
      background: var(--selected);
    }
  }
  .trace {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 6px 12px 6px 10px;
    container: unit / inline-size;
    flex: 1;
    min-width: 0;
    min-height: 44px;
    max-width: 100%;
    overflow-wrap: anywhere;
    border-radius: 7px;
    background: var(--surface);
    border: 1px solid var(--line);
    color: var(--ink);
    font: inherit;
    font-weight: 550;
    cursor: pointer;
    box-shadow: 0 1px 2px #14264208;
    .direction {
      display: grid;
      width: 12px;
      flex: none;
      place-items: center;
    }
    .unit-name,
    .purpose {
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    .purpose,
    small {
      display: none;
      color: var(--soft);
      font-size: 12px;
      font-weight: 400;
    }
    @container unit (min-width: 168px) {
      small {
        display: block;
        margin-left: auto;
        white-space: nowrap;
        font-variant-numeric: tabular-nums;
      }
    }
    @container unit (min-width: 390px) {
      .purpose {
        display: block;
        margin-inline: 8px;
      }
      .unit-name {
        flex: 0 0 auto;
        max-width: 35%;
      }
    }
    i {
      width: 7px;
      height: 7px;
      border-radius: 2px;
    }
    &.other {
      color: var(--soft);
      box-shadow: none;
      background: transparent;
      i,
      svg {
        opacity: 0.45;
      }
    }
    &.usedBy,
    &.uses,
    &.both {
      border-color: color-mix(in srgb, currentColor 50%, var(--line));
      background: color-mix(in srgb, currentColor 6%, var(--surface));
    }
    &.current,
    &:hover {
      border-color: var(--accent);
      box-shadow: inset 0 0 0 1px var(--accent);
      color: var(--accent);
      background: var(--selected);
    }
  }
  header .usedBy,
  .units button.usedBy,
  .units button.both {
    color: var(--accent);
  }
  header .uses,
  .units button.uses {
    color: var(--uses);
  }
  @container (max-width: 700px) {
    header {
      gap: 9px;
      min-height: 38px;
      .hint {
        display: none;
      }
    }
    .ladder {
      --label: 0px;
      --branch: 10px;
    }
    h2 {
      grid-column: 3;
      margin: 0 0 5px var(--branch);
      text-align: left;
    }
    .rank {
      grid-row: 1 / span 2;
    }
    .units {
      grid-column: 3;
      gap: 5px;
    }
  }
  @container (max-width: 450px) {
    .unit {
      flex-basis: 118px;
    }
    .trace {
      min-height: 38px;
      padding-inline: 7px;
    }
    header {
      gap: 7px;
      flex-wrap: wrap;
      padding-block: 4px;
    }
  }
  @media (pointer: coarse) {
    .units button {
      min-height: 44px;
    }
  }
`;
