import { css } from '@emotion/react';
import styled from '@emotion/styled';

export const Root = styled.div`
  position: relative;
  height: 100%;
  min-height: 420px;
  display: grid;
  grid-template-columns: var(--library-width, 260px) minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  background: var(--surface);
  overflow-wrap: anywhere;
  button {
    white-space: nowrap;
  }
  [data-list='hidden'] &[data-catalog='workflow'] {
    grid-template-columns: minmax(0, 1fr);
  }
  .MuiButton-root {
    flex-shrink: 0;
  }
  @media (max-width: 760px) {
    display: flex;
    flex-direction: column;
    min-height: 780px;
    &[data-catalog='workflow'],
    &[data-catalog='run'] {
      min-height: 0;
    }
  }
`;

export const Activity = styled.div`
  position: absolute;
  inset: 10px 0 auto;
  width: fit-content;
  margin: auto;
  z-index: 1;
  padding: 6px 12px;
  border-radius: 6px;
  border: 1px solid var(--line);
  background: var(--surface);
  pointer-events: none;
`;

const Column = styled.div`
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
`;

export const Main = styled(Column)`
  @media (max-width: 760px) {
    flex: 1;
  }
`;

export const Editor = styled(Column)`
  flex: 1;
  overflow: auto;
`;

export const Side = styled(Column)`
  padding: 12px;
  gap: 12px;
  border-right: 1px solid var(--line);
  @media (max-width: 760px) {
    height: 216px;
    [data-catalog='run'] > & {
      flex: 0 0 min(35dvh, 230px);
    }
    [data-catalog='skill'] > &:has(.MuiAutocomplete-root) {
      height: 268px;
    }
    [data-catalog='workflow'] > & {
      flex: 0 0 min(38dvh, 256px);
    }
    border-bottom: 1px solid var(--line);
    gap: 6px;
  }
`;

export const Scroll = styled.div`
  overflow: auto;
  flex: 1;
  min-height: 0;
`;

const buttons = css`
  button {
    border: 0;
    background: none;
    padding: 3px 6px;
    font: inherit;
    border-radius: 5px;
    cursor: pointer;
    &:enabled:hover {
      background: var(--plane);
    }
    &:disabled {
      cursor: default;
      opacity: 0.28;
    }
  }
`;

export const List = styled(Scroll)`
  color: var(--soft);
  ${buttons}
`;

const row = css`
  display: flex;
  align-items: center;
  gap: 8px;
`;

export const Group = styled.div`
  ${row}
  padding: 8px 4px 3px 9px;
  font-size: 12px;
  button {
    margin-left: auto;
    font-size: 16px;
  }
`;

export const Entry = styled.button`
  ${row}
  && {
    width: 100%;
    padding: 7px 10px;
    text-align: left;
    color: var(--ink);
    justify-content: space-between;
    white-space: normal;
    &[aria-current='true'],
    &[aria-current='true']:hover {
      background: var(--selected);
      color: var(--accent);
      font-weight: 600;
    }
  }
  small {
    color: var(--soft);
    white-space: nowrap;
  }
`;

export const Bar = styled.div`
  ${row}
  padding: 10px 20px;
  flex-wrap: wrap;
  justify-content: space-between;
  border-bottom: 1px solid var(--line);
  &[data-kind='workflow'] {
    border-bottom: 0;
    padding-block: 8px 0;
    @media (max-width: 760px) {
      > div:has(> button:disabled:only-child) {
        display: none;
      }
    }
  }
  h2 {
    font-size: 16px;
    font-weight: 650;
  }
  @media (max-width: 760px) {
    padding: 10px;
  }
`;

export const Actions = styled.div`
  ${row}
  flex-wrap: wrap;
`;

export const SkillSearch = styled(Actions)`
  align-items: flex-start;
  > .MuiAutocomplete-root {
    flex: 1 1 160px;
  }
  > div:last-child {
    flex: 4 1 350px;
    min-width: 0;
    align-items: flex-start;
    .MuiAutocomplete-root {
      flex: 1;
    }
  }
`;

export const SkillPreload = styled(Actions)`
  label {
    margin: 0;
    gap: 4px;
  }
  small {
    flex: 1 1 280px;
    color: var(--soft);
    line-height: 1.4;
  }
`;

export const Hint = styled.div`
  padding: 5px 20px;
  color: var(--soft);
  font-size: 12px;
  &:empty {
    padding: 0;
  }
`;

const Grid = styled.div`
  display: grid;
  width: 100%;
  margin: auto;
  padding: 24px;
  grid-template-columns: minmax(0, 1fr);
  @media (max-width: 760px) {
    padding: 12px;
  }
`;

export const Fields = styled(Grid)`
  gap: 18px;
  &[data-kind='skill'] {
    max-width: none;
    height: 100%;
    min-height: 400px;
    gap: 12px;
    grid-template-rows: repeat(4, auto) minmax(180px, 1fr);
    &:has(> :nth-child(6)) {
      grid-template-rows: repeat(5, auto) minmax(180px, 1fr);
    }
    --md-fill: 100%;
    --md-pane: 1fr;
    --md-body: 100%;
    @media (min-width: 761px) {
      padding: 16px 20px;
    }
  }
  &[data-kind='task'] {
    gap: 12px;
    @media (min-width: 761px) {
      padding: 16px 20px;
    }
  }
  &[data-kind='workflow'] {
    &:has(> :nth-child(2)) {
      grid-template-columns: minmax(145px, 25%) 1fr;
    }
    padding: 14px 20px 10px;
    &:has(> :only-child) {
      padding-block: 0 8px;
      label {
        clip-path: inset(50%);
        width: 1px;
        height: 1px;
      }
      .MuiInput-root {
        margin-top: 0;
        color: var(--soft);
        &:not(:hover):before {
          border: 0;
        }
        &:focus-within {
          color: var(--ink);
        }
      }
    }
    max-width: none;
    @media (max-width: 760px) {
      &:has(> :nth-child(2)) {
        grid-template-columns: 1fr;
      }
      padding: 12px;
    }
  }
`;

export const Origin = styled.span`
  background: var(--selected);
  color: var(--accent);
  font-size: 11px;
  font-weight: 550;
  padding: 2px 6px;
  border-radius: 4px;
`;

export const Counts = styled.span`
  color: var(--soft);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
`;

export const ViewTask = styled.button`
  min-width: 0;
  && {
    white-space: normal;
  }
  padding: 3px 2px;
  background: transparent;
  color: inherit;
  font: inherit;
  border: 0;
  cursor: pointer;
  text-align: left;
  overflow-wrap: anywhere;
  &:hover,
  &:focus-visible {
    color: var(--accent);
    text-decoration: underline;
  }
`;

export const Order = styled.span`
  ${buttons}
  button {
    min-width: 24px;
    color: inherit;
  }
  margin-left: auto;
  display: flex;
  color: var(--soft);
  font-size: 14px;
`;

export const SheetBar = styled(Bar)`
  padding: 0 0 8px;
  border: none;
  flex-wrap: wrap;
`;
