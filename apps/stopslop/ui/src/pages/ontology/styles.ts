import styled from '@emotion/styled';

export const Page = styled.main`
  container: editor / inline-size;
  height: 100%;
  display: flex;
  flex-direction: column;
  min-width: 0;
  background: var(--surface);
  color: var(--ink);
  overflow-wrap: anywhere;
  h1,
  h2 {
    font-weight: 600;
    line-height: 1.4;
  }
  h1 {
    font-size: 21px;
    letter-spacing: -0.5px;
  }
  h2 {
    font-size: 14px;
    letter-spacing: -0.15px;
  }
  small {
    font-size: 12px;
    color: var(--soft);
    font-weight: 400;
  }
  .sentence {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0 6px;
    align-items: baseline;
  }
  .sentence b {
    color: var(--soft);
    font-weight: 400;
  }
  button:not([class*='Mui']) {
    font: inherit;
    cursor: pointer;
    color: inherit;
    background: none;
    text-align: left;
    border: none;
    &:focus-visible {
      outline: 2px solid var(--focus);
      outline-offset: -2px;
    }
  }
  .MuiAlert-root {
    max-height: 24vh;
    overflow: auto;
    flex: none;
  }
`;

export const Navigation = styled.header`
  display: flex;
  align-items: center;
  gap: 6px;
  min-height: 42px;
  border-bottom: 1px solid var(--line);
  padding: 0 14px 0 0;
  > button {
    flex: none;
    white-space: nowrap;
  }
  .origin,
  .scope {
    margin-right: 6px;
  }
  .browse,
  .short {
    display: none;
  }
  @container editor (max-width:760px) {
    padding: 0 6px;
    .scope,
    .origin,
    .refresh {
      display: none;
    }
    .browse {
      display: inline-flex;
    }
  }
  @container editor (max-width:500px) {
    gap: 2px;
    > button {
      min-width: 0;
    }
    .short {
      display: inline;
    }
    .full,
    > button.MuiButton-contained .MuiButton-startIcon {
      display: none;
    }
  }
`;

export const Body = styled.div`
  display: grid;
  min-height: 0;
  flex: 1;
  grid-template-columns: clamp(225px, 23%, 290px) minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  > article {
    container: detail / inline-size;
    padding: clamp(16px, 2.2cqi, 32px);
    overflow: auto;
  }
  @container editor (max-width:760px) {
    grid-template-columns: minmax(0, 1fr);
    &[data-browse='false'] > nav,
    &[data-browse='true'] > article {
      display: none;
    }
  }
`;

export const Rail = styled.nav`
  padding: 12px 10px 24px;
  overflow: auto;
  border-right: 1px solid var(--line);
  background: color-mix(in srgb, var(--plane) 52%, var(--surface));
  > div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-left: 9px;
    margin: 15px 0 4px;
  }
  > div:last-of-type {
    border-top: 1px solid var(--line);
    padding-top: 12px;
  }
  h2 {
    font-size: 12px;
    color: var(--soft);
  }
  h2 small {
    margin-left: 3px;
  }
  p {
    color: var(--soft);
    padding: 4px 9px;
  }
  && > button {
    padding: 6px 9px;
    width: 100%;
    border-radius: 6px;
    display: flex;
    align-items: center;
    gap: 8px;
    line-height: 1.55;
    &.type {
      justify-content: space-between;
    }
    &.relationship {
      font-size: 12px;
    }
    .sentence {
      gap: 0 4px;
    }
    &:hover {
      background: var(--plane);
    }
    &[aria-current] {
      background: color-mix(in srgb, var(--ink) 8%, transparent);
      font-weight: 600;
    }
    svg {
      width: 16px;
      color: var(--soft);
    }
  }
`;

export const Intro = styled.div`
  margin-bottom: 22px;
  > p,
  details p {
    white-space: pre-line;
    line-height: 1.55;
    margin-top: 5px;
    max-width: 94ch;
    color: var(--soft);
  }
  details {
    font-size: 12px;
    margin-top: 7px;
    summary {
      cursor: pointer;
      color: var(--soft);
      width: fit-content;
    }
    small {
      display: block;
    }
  }
`;

export const Title = styled.div`
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  > svg {
    color: var(--soft);
    font-size: 21px;
  }
  > button {
    margin-left: 4px;
  }
`;

export const Panels = styled.div`
  display: grid;
  gap: 24px;
  grid-template-columns: minmax(0, 1fr);
  max-width: 1120px;
  section {
    min-width: 0;
    container: block-area / inline-size;
  }
  @container detail (min-width:1230px) {
    max-width: 2100px;
    grid-template-columns: minmax(0, 4fr) minmax(0, 5fr);
    section:only-child {
      grid-column: 1/-1;
      max-width: 1050px;
    }
  }
`;

export const Heading = styled.div`
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  min-height: 29px;
  margin-bottom: 7px;
  * + & {
    margin-top: 16px;
  }
  small {
    padding-left: 4px;
  }
`;

export const Rule = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 18px;
  padding: 21px 16px 16px;
  border: 1px solid var(--line);
  border-radius: 8px;
  .endpoints,
  .end-links {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .endpoints {
    .MuiFormControl-root {
      flex: 1;
      min-width: 0;
    }
    svg {
      font-size: 16px;
      color: var(--soft);
    }
    @container block-area (max-width:490px) {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
      gap: 16px;
      > svg {
        display: none;
      }
    }
  }
`;

export const Rows = styled.div`
  border: 1px solid var(--line);
  border-radius: 8px;
  overflow: hidden;
  > p {
    padding: 18px 14px;
    color: var(--soft);
  }
  > a {
    padding: 14px;
    display: flex;
    gap: 9px;
    color: inherit;
    text-decoration: none;
    &:hover {
      background: var(--plane);
    }
  }
  small {
    display: block;
  }
  && > button {
    display: grid;
    align-items: center;
    gap: 6px 14px;
    width: 100%;
    padding: 11px 14px;
    line-height: 1.55;
    &:hover {
      background: var(--plane);
    }
    > svg {
      color: var(--soft);
      font-size: 16px;
    }
  }
  &&& > * + * {
    border-top: 1px solid var(--line);
  }
  .field {
    grid-template-columns: minmax(90px, 18%) 65px 66px minmax(0, 1fr) 16px;
    code {
      font-size: 12px;
      font-weight: 600;
    }
    strong {
      color: var(--critical);
      font-weight: 500;
      display: block;
    }
    .kind,
    .requirement {
      font-size: 12px;
    }
    .requirement[data-required='false'] {
      color: var(--soft);
    }
  }
  .relation {
    grid-template-columns: minmax(160px, 26%) minmax(0, 1fr) 46px 16px;
    .sentence {
      font-weight: 500;
    }
    .count {
      color: var(--soft);
      font-size: 12px;
      text-align: right;
    }
    > svg {
      grid-column: 4;
    }
  }
  .explain {
    color: var(--soft);
  }
  .explain small {
    display: block;
  }
  .explain small {
    margin-top: 3px;
  }
  @container block-area (max-width:660px) {
    .field,
    .relation {
      grid-template-columns: 1fr auto auto 16px;
    }
    .explain {
      grid-column: 1/-1;
      grid-row: 2;
    }
    .relation .count {
      grid-column: 3;
    }
    && > button {
      padding: 11px;
      gap: 4px 8px;
    }
    .field > svg {
      grid-column: 4;
      grid-row: 1;
    }
    .explain:empty {
      display: none;
    }
  }
`;
