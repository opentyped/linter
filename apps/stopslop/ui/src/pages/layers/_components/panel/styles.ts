import styled from '@emotion/styled';

export const Details = styled.aside`
  display: flex;
  flex-direction: column;
  width: clamp(335px, 30vw, 460px);
  min-height: 0;
  overflow: hidden;
  border-left: 1px solid var(--line);
  background: var(--surface);
  overflow-wrap: anywhere;
  font-variant-numeric: tabular-nums;
  header {
    border-bottom: 1px solid var(--line);
    padding: 10px 12px 10px 16px;
    max-height: 40%;
    overflow: auto;
    flex: none;
  }
  h2 {
    font-size: 13px;
  }
  h2 + p {
    margin-top: 6px;
  }
  p {
    color: var(--soft);
    font-size: 12px;
  }
  .title,
  .scope,
  .meta,
  h3 {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .title,
  .scope {
    justify-content: space-between;
  }
  .title h2 {
    flex: 1;
    font-size: 15px;
    letter-spacing: -0.15px;
    &:focus {
      outline: none;
    }
  }
  .meta {
    flex-wrap: wrap;
    margin: 4px 4px 0 0;
    gap: 4px 12px;
    color: var(--soft);
    font-size: 12px;
  }
  .meta svg {
    display: inline;
    width: 13px;
    height: 13px;
    vertical-align: middle;
  }
  a,
  .reveal,
  .meta button {
    color: var(--accent);
    text-decoration: none;
    cursor: pointer;
    &:hover {
      text-decoration: underline;
    }
  }
  .reveal,
  .meta button {
    background: none;
    padding: 0;
    border: 0;
    font: inherit;
    overflow-wrap: anywhere;
  }
  .content {
    overflow: auto;
    min-height: 0;
    flex: 1;
    overscroll-behavior: contain;
  }
  section {
    padding: 14px 16px;
  }
  section + section {
    border-top: 1px solid var(--line);
  }
  h3 {
    font-size: 13px;
    font-weight: 600;
    margin: 14px 0 5px;
  }
  h3:first-child {
    margin-top: 0;
  }
  h3 span,
  h2 small {
    color: var(--soft);
    font-weight: 400;
  }
  .swatch {
    width: 15px;
    height: 2px;
  }
  .list {
    max-height: clamp(158px, 24dvh, 295px);
    overflow: auto;
    margin-inline: -7px;
  }
  .fill {
    display: flex;
    height: 100%;
    flex-direction: column;
  }
  .fill .list {
    flex: 1;
    max-height: none;
    margin-top: 8px;
  }
  .scoped .list {
    max-height: clamp(130px, 19dvh, 230px);
  }
  .list ul {
    position: relative;
    padding: 0;
    list-style: none;
  }
  .list li {
    position: absolute;
    top: 0;
    width: 100%;
  }
  .list button:not([aria-haspopup]),
  summary {
    display: block;
    padding: 7px;
    border: 0;
    border-radius: 5px;
    background: none;
    font: inherit;
    color: inherit;
    cursor: pointer;
    width: 100%;
    overflow-wrap: anywhere;
    text-align: left;
    &:hover {
      background: var(--plane);
    }
    &:focus-visible {
      outline-offset: -2px;
    }
  }
  .list strong {
    font-weight: 600;
  }
  .source-path {
    display: flex;
    span {
      white-space: nowrap;
      text-overflow: ellipsis;
      overflow: hidden;
    }
    span:last-child {
      flex: none;
      max-width: 100%;
    }
  }
  .count {
    float: right;
    color: var(--soft);
  }
  .list summary {
    display: list-item;
    color: var(--soft);
    font-size: 12px;
    padding-top: 3px;
  }
  .connection {
    border-bottom: 1px solid var(--line);
    padding-block: 4px;
    & > button {
      padding-bottom: 3px;
    }
  }
  .purpose {
    margin-top: 6px;
  }
  .warning {
    color: light-dark(#b63632, #ff9990);
    font-weight: 600;
    &[data-flow='Cycle'] {
      color: light-dark(#88530e, #ffc065);
    }
  }
  .pair {
    padding: 4px 0;
    margin-left: 10px;
    border-left: 2px solid var(--line);
    font-size: 12px;
  }
  .pair p {
    padding-left: 7px;
  }
  .problem {
    padding: 9px 7px;
    display: grid;
    gap: 4px;
    border-bottom: 1px solid var(--line);
  }
  .list .problem .path {
    padding: 3px 0;
    color: var(--accent);
    font-size: 12px;
  }
  .against::before {
    color: var(--critical);
    content: '▲ ';
  }
  @media (max-width: 800px) {
    width: 100%;
    border-left: 0;
    border-top: 1px solid var(--line);
  }
`;
