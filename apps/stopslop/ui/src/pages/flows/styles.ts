import styled from '@emotion/styled';

export const MapArea = styled.section`
  grid-area: map;
  min-height: 0;
  min-width: 0;
  .node div {
    display: flex;
    align-items: center;
  }
  .drawing > svg {
    display: block;
    color: light-dark(#96a5bb, #697991);
    stroke-width: 1.65;
    text {
      font-size: 11px;
      font-weight: 650;
      fill: var(--soft);
    }
    [data-loop='true'] {
      color: var(--split);
    }
    [data-taken='true'] {
      color: var(--traced);
      stroke-width: 2.5;
    }
    [data-active='true'] {
      color: var(--accent);
      stroke-width: 2.5;
    }
    :is([data-loop='true'], [data-taken='true'], [data-active='true']) text {
      fill: currentColor;
    }
  }
  .node {
    position: absolute;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: center;
    gap: 5px;
    padding: 7px 13px;
    background: var(--surface);
    color: var(--ink);
    border: 1px solid light-dark(#cdd6e3, #435069);
    border-radius: 10px;
    text-decoration: none;
    box-shadow: 0 2px 4px #14264209;
    min-width: 0;
    div {
      gap: 7px;
      min-width: 0;
    }
    svg {
      color: var(--soft);
      font-size: 17px;
    }
    strong,
    code,
    b {
      white-space: nowrap;
      text-overflow: ellipsis;
      overflow: hidden;
    }
    strong {
      font-size: 14px;
      font-weight: 650;
    }
    > span {
      display: -webkit-box;
      -webkit-line-clamp: 2;
      -webkit-box-orient: vertical;
      line-height: 1.25;
      overflow-wrap: anywhere;
      overflow: hidden;
      font-size: 12px;
      color: var(--soft);
    }
    small,
    .count {
      font-size: 11px;
      font-weight: 650;
      color: var(--accent);
    }
    .count {
      margin-left: auto;
      color: var(--traced);
    }
    code {
      font-size: 12px;
    }
    &[data-kind='branch'] svg,
    code {
      color: var(--split);
    }
    &[data-kind='end'] svg,
    b {
      color: var(--traced);
    }
    b {
      font-size: 12px;
      font-weight: 600;
    }
    &[data-visited='true'] {
      border-color: var(--traced);
    }
    &:hover {
      border-color: var(--accent);
    }
    &[aria-current] {
      border-color: var(--accent);
      box-shadow:
        0 0 0 1px var(--accent),
        0 0 0 5px color-mix(in srgb, var(--accent) 10%, transparent);
      background: color-mix(in srgb, var(--selected) 48%, var(--surface));
      strong,
      svg {
        color: var(--accent);
      }
    }
  }
`;

export const Panel = styled.aside`
  grid-area: detail;
  min-width: 0;
  overflow: auto;
  scrollbar-width: thin;
  border-left: 1px solid var(--line);
  background: var(--surface);
  overflow-wrap: anywhere;
  section {
    padding: 18px 20px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 9px;
    border-bottom: 1px solid var(--line);
  }
  .close {
    justify-self: end;
    grid-column: 2;
    grid-row: 1;
    color: var(--soft);
  }
  section:first-child > header {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
  }
  h2 {
    font-size: 19px;
    line-height: 1.25;
    margin-top: -2px;
    letter-spacing: -0.025em;
  }
  h3 {
    font-size: 13px;
    font-weight: 650;
  }
  svg {
    font-size: 16px;
    flex: none;
  }
  a {
    color: var(--accent);
    text-decoration: none;
  }
  a:hover {
    text-decoration: underline;
  }
  code,
  dl {
    font: 12px/1.6 var(--mono);
  }
  p,
  small,
  summary {
    color: var(--soft);
    font-size: 12px;
  }
  summary {
    cursor: pointer;
    font-weight: 550;
  }
  summary:hover {
    color: var(--accent);
  }
  h3,
  .exit,
  .change,
  .repeats,
  .definition span + span {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .definition {
    display: grid;
    gap: 7px;
    padding: 12px;
    background: var(--plane);
    border-radius: 7px;
    color: var(--ink);
    &:hover {
      background: var(--selected);
      text-decoration: none;
    }
    b {
      color: var(--accent);
    }
    span + span {
      font-size: 12px;
      font-weight: 550;
      color: var(--accent);
    }
  }
  .repeats {
    flex-wrap: wrap;
    max-height: 88px;
    overflow-y: auto;
    a {
      font-size: 12px;
      padding: 2px 6px;
      background: var(--plane);
      border-radius: 4px;
    }
    [aria-current] {
      background: var(--selected);
      font-weight: 700;
    }
  }
  .exit {
    padding: 8px 10px;
    font-weight: 500;
    background: var(--plane);
    border-radius: 6px;
    &:hover {
      background: var(--selected);
      text-decoration: none;
    }
    b {
      color: var(--soft);
      width: 30px;
      flex: none;
    }
    svg {
      margin-left: auto;
    }
    &[data-taken='true'] {
      box-shadow: inset 3px 0 var(--traced);
      background: color-mix(in srgb, var(--traced) 9%, transparent);
      color: var(--traced);
    }
  }
  .condition,
  .expressions {
    color: var(--split);
    display: grid;
    gap: 3px;
  }
  .expressions ~ h3 {
    margin-top: 8px;
  }
  .outcome,
  .snapshot h3 span {
    color: var(--traced);
  }
  .snapshot h3 span {
    margin-left: auto;
    font-size: 12px;
  }
  .change {
    flex-wrap: wrap;
    font: 12px var(--mono);
    code {
      margin-right: auto;
    }
    span,
    svg {
      color: var(--soft);
    }
    b {
      color: var(--traced);
    }
  }
  dl {
    margin-top: 6px;
  }
  dl div {
    display: flex;
    flex-wrap: wrap;
    gap: 0 12px;
    justify-content: space-between;
  }
  dt {
    color: var(--soft);
  }
  .stale {
    color: var(--warn);
  }
  blockquote {
    padding-left: 12px;
    border-left: 2px solid var(--line);
    line-height: 1.55;
    a {
      display: block;
      font-size: 12px;
      margin-top: 6px;
    }
    svg {
      vertical-align: middle;
      font-size: 14px;
    }
  }
  @media (max-width: 800px) {
    border-left: 0;
    border-top: 1px solid var(--line);
    section {
      padding: 14px;
    }
  }
`;
