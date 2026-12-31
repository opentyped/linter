import styled from '@emotion/styled';

export const Catalog = styled.div`
  display: grid;
  grid-template-columns: minmax(122px, 2fr) minmax(145px, 3fr);
  width: min(510px, calc(100vw - 40px));
  height: min(440px, 65vh);
  font-size: 13px;
  > * {
    overflow: auto;
    padding: 6px;
  }
  nav {
    border-right: 1px solid var(--line);
  }
  h4 {
    color: var(--soft);
    font-size: 11px;
    padding: 7px;
    margin: 0;
  }
  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 5px;
    padding: 7px;
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    border: 0;
    border-radius: 5px;
    width: 100%;
    background: transparent;
    cursor: pointer;
    &:hover {
      background: var(--control-hover);
    }
    &[aria-pressed='true'],
    &[aria-current] {
      color: var(--accent);
      background: var(--selected);
    }
    small {
      white-space: nowrap;
      font-variant-numeric: tabular-nums;
    }
    svg {
      font-size: 15px;
    }
  }
`;

export const Diagram = styled.div`
  --wire: light-dark(#a0a9ba, #596678);
  align-self: center;
  height: max-content;
  a {
    text-decoration: none;
  }
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 60px;
  font-size: 13px;
  button,
  a {
    font: inherit;
    cursor: pointer;
    text-align: left;
    padding: 0;
    color: inherit;
    background: none;
    border: none;
  }
  a,
  .owner button,
  .pages button {
    display: inline-flex;
    align-items: center;
    gap: 2px;
  }
  svg {
    font-size: 15px;
  }
  article,
  .center {
    isolation: isolate;
    position: relative;
    border: 1px solid var(--control-border);
    background: var(--surface);
    border-radius: 10px;
    box-shadow: var(--control-shadow);
  }
  small {
    display: block;
    font-size: 11px;
    font-weight: 550;
    color: var(--soft);
  }
  article {
    width: 248px;
    height: 92px;
    &[data-kind='Operation'] small {
      color: var(--verb);
    }
    &[data-kind='Resource'] small {
      color: light-dark(#087354, #72cbac);
    }
    &[data-kind='Surface'] small {
      color: var(--accent);
    }
    button {
      display: flex;
      flex-direction: column;
      justify-content: flex-start;
      gap: 3px;
      width: 100%;
      height: 100%;
      padding: 9px 12px;
      line-height: 1.26;
      border-radius: inherit;
    }
    strong,
    span {
      display: block;
      width: 100%;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    strong {
      font-weight: 600;
      font-size: 14px;
    }
    span {
      font-size: 12px;
      line-height: 1.28;
      color: var(--soft);
      white-space: normal;
      display: -webkit-box;
      -webkit-box-orient: vertical;
      -webkit-line-clamp: 2;
    }
    span[data-entry='true'] {
      font: 11.5px/1.35 var(--mono);
    }
    .usage {
      width: 100%;
      white-space: nowrap;
      text-overflow: ellipsis;
      overflow: hidden;
      font-weight: 400;
      color: var(--soft);
    }
    a {
      position: absolute;
      top: 6px;
      right: 8px;
      padding: 2px 4px;
      color: var(--soft);
      border-radius: 4px;
      font-size: 11px;
      font-weight: 550;
      svg {
        font-size: 12px;
      }
      &[aria-current],
      &:hover {
        background: var(--selected);
      }
    }
    &:hover {
      border-color: var(--accent);
    }
  }
  .center {
    width: 318px;
    padding: 18px;
    border-color: color-mix(in srgb, var(--accent) 45%, var(--line));
    box-shadow: 0 3px 14px light-dark(#244b7d0e, #0002);
    h3 {
      margin: 8px 0;
      font-size: 20px;
      letter-spacing: -0.03em;
    }
    small,
    .details {
      color: var(--accent);
    }
    p {
      margin: 10px 0;
      line-height: 1.55;
      color: var(--soft);
    }
    p b {
      display: block;
      text-transform: capitalize;
      font-size: 11px;
      font-weight: 600;
    }
    .owner {
      border-top: 1px solid var(--line);
      min-height: 32px;
      display: flex;
      justify-content: space-between;
      align-items: center;
      gap: 8px;
      a {
        font-size: 12px;
        color: var(--soft);
      }
      button {
        font-weight: 550;
      }
      svg {
        color: var(--soft);
      }
    }
    a:hover,
    button:hover {
      color: var(--accent);
      text-decoration: underline;
    }
    .details {
      margin-top: 5px;
      font-weight: 550;
    }
  }
  .incoming,
  .outgoing {
    position: relative;
    display: grid;
    gap: 12px;
    &::before,
    &::after,
    article::before {
      content: '';
      position: absolute;
      background: var(--wire);
    }
    &::before {
      width: 1px;
      top: 46px;
      bottom: 46px;
    }
    &:has(.pages) {
      margin-block: 28px;
    }
    &::after,
    article::before {
      width: 30px;
      top: 50%;
      height: 1px;
    }
    article::after {
      content: '';
      position: absolute;
      top: calc(50% - 3px);
      height: 0;
      border-block: 4px solid transparent;
      border-left: 6px solid var(--wire);
    }
    .pages {
      position: absolute;
      top: calc(100% + 6px);
      width: 100%;
      display: flex;
      justify-content: center;
      align-items: center;
      gap: 10px;
      color: var(--soft);
      font-size: 12px;
      button {
        padding: 4px;
      }
      button:disabled {
        opacity: 0.35;
      }
    }
  }
  .incoming {
    &::before {
      right: -31px;
    }
    &::after {
      right: -60px;
    }
    article::before {
      right: -31px;
    }
    article::after {
      right: -31px;
    }
  }
  .outgoing {
    &::before {
      left: -31px;
    }
    &::after {
      left: -60px;
    }
    article::before {
      left: -31px;
    }
    article::after {
      left: -7px;
    }
  }
  &[data-stacked='true'] {
    flex-direction: column;
    gap: 18px;
    .incoming,
    .outgoing {
      display: flex;
      justify-content: center;
      gap: 8px;
      width: 100%;
      &:has(.pages) {
        margin: 0;
      }
      &::before {
        left: 50%;
        width: 1px;
        height: 18px;
      }
      &::after {
        display: none;
      }
      article {
        width: 174px;
        min-height: 92px;
        height: auto;
      }
      .usage {
        white-space: normal;
        display: -webkit-box;
        -webkit-box-orient: vertical;
        -webkit-line-clamp: 2;
      }
      article button {
        padding: 8px;
      }
      article strong {
        font-size: 13px;
      }
      article::before,
      article::after {
        display: none;
      }
      .pages {
        width: 100%;
        height: 22px;
      }
    }
    .incoming {
      &::before {
        top: 100%;
      }
      .pages {
        top: -24px;
      }
      &:has(.pages) {
        margin-top: 24px;
      }
    }
    .outgoing {
      &::before {
        top: -18px;
      }
      &:has(.pages) {
        margin-bottom: 24px;
      }
    }
    .center {
      padding: 12px;
      width: 356px;
    }
    .center p {
      line-height: 1.35;
      margin-block: 7px;
    }
    .center p b {
      display: inline;
      margin-right: 4px;
    }
    .center h3 {
      font-size: 17px;
      margin: 6px 0;
    }
  }
`;
