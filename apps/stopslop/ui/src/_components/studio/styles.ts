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
  .MuiButton-root {
    flex-shrink: 0;
  }
  @media (max-width: 760px) {
    display: flex;
    flex-direction: column;
    min-height: 780px;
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
  padding: 12px 20px;
  justify-content: space-between;
  border-bottom: 1px solid var(--line);
  h2 {
    font-size: 16px;
    font-weight: 650;
  }
  @media (max-width: 760px) {
    flex-wrap: wrap;
    padding: 10px;
  }
`;

export const Actions = styled.div`
  ${row}
  flex-wrap: wrap;
`;

export const Hint = styled.div`
  padding: 8px 20px;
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
    grid-template-rows: minmax(0, 1fr);
    &:has(> :nth-child(2)) {
      grid-template-rows: auto minmax(0, 1fr);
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
    padding: 18px 20px 0;
    max-width: none;
    @media (max-width: 760px) {
      &:has(> :nth-child(2)) {
        grid-template-columns: 1fr;
      }
      padding: 12px;
    }
  }
`;

export const TaskOptions = styled.div`
  ${row}
  flex-wrap: wrap;
  column-gap: 22px;
  .MuiAutocomplete-root {
    flex: 1 1 240px;
    min-width: 0;
    .MuiAutocomplete-inputRoot .MuiAutocomplete-input {
      min-width: min(9ch, 100%);
    }
  }
  .MuiFormControlLabel-root {
    margin-right: 0;
  }
`;

export const Flow = styled.div`
  flex: 1;
  min-height: 355px;
  background: var(--plane);
  border-bottom: 1px solid var(--line);
  --xy-controls-button-background-color: var(--surface);
  --xy-controls-button-color: var(--ink);
`;

const panel = css`
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: 10px;
`;

export const Card = styled.div`
  ${panel}
  width: 274px;
  box-shadow: 0 2px 6px #0b23440a;
  padding: 12px;
  &:has(.MuiTabs-root) {
    padding-top: 0;
  }
  .react-flow__handle {
    top: 22px;
    background: var(--accent);
    width: 9px;
    height: 9px;
  }
`;

export const CardBar = styled(Bar)`
  padding: 9px 0;
  border: none;
  color: var(--accent);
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

export const ViewStage = styled(ViewTask)`
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  strong {
    color: var(--ink);
  }
  span {
    font-weight: 550;
  }
`;

export const Queue = styled.div`
  margin: 10px 0;
  max-height: 32vh;
  overflow: auto;
`;

export const Row = styled.div`
  ${row}
  border-top: 1px solid var(--line);
  font-size: 12px;
  padding: 4px 0;
  > span:first-of-type {
    color: var(--soft);
    font-variant-numeric: tabular-nums;
  }
`;

export const Order = styled.span`
  ${buttons}
  button {
    min-width: 24px;
  }
  margin-left: auto;
  display: flex;
  color: var(--soft);
  font-size: 14px;
`;

export const Sheet = styled(Grid)`
  gap: 8px;
`;

export const SheetBar = styled(Bar)`
  padding: 0 0 8px;
  border: none;
  flex-wrap: wrap;
  > strong {
    margin-left: auto;
  }
`;

const prose = css`
  white-space: pre-wrap;
  line-height: 1.6;
`;

export const Request = styled.p`
  ${prose}
  margin: 10px 0;
`;

export const Item = styled.details`
  ${panel}
  > summary {
    padding: 11px 14px;
    cursor: pointer;
    strong {
      float: right;
      font-size: 12px;
      color: var(--soft);
    }
  }
  &[data-current='true'] {
    border-color: var(--accent);
    > summary {
      color: var(--accent);
      background: var(--selected);
      border-radius: 9px;
    }
  }
  pre {
    ${prose}
    padding: 12px;
    background: var(--plane);
    border: 1px solid var(--line);
    border-radius: 6px;
  }
`;

export const ItemFields = styled(Fields)`
  padding: 14px 16px;
  border-top: 1px solid var(--line);
  gap: 12px;
`;

export const Snapshot = styled.div`
  ${prose}
  display: grid;
  gap: 10px;
  padding: 16px;
  summary {
    padding: 0;
    color: var(--accent);
    cursor: pointer;
  }
`;
