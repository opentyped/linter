import styled from '@emotion/styled';
import Dialog from '@mui/material/Dialog';

export const Field = styled.div`
  min-width: 0;
  container-type: inline-size;
  .MuiInputBase-root {
    font: 13px/1.5 var(--mono);
    min-height: 38px;
    padding-right: 5px;
    gap: 4px;
  }
  .MuiFormHelperText-root {
    margin-inline: 2px;
    overflow-wrap: anywhere;
    line-height: 1.45;
  }
  .MuiIconButton-root {
    color: var(--accent);
    border-radius: 5px;
  }
  .MuiIconButton-root:hover,
  .Mui-focusVisible {
    background: var(--selected);
  }
  .Mui-focusVisible {
    outline: 2px solid var(--focus);
  }
  small {
    color: var(--soft);
    font-size: 12px;
    white-space: nowrap;
    margin-right: 4px;
  }
  @container (max-width: 210px) {
    small {
      display: none;
    }
  }
`;

export const Picker = styled(Dialog)`
  .MuiDialog-paper {
    background: var(--surface);
    color: var(--ink);
    border: 1px solid var(--line);
    width: min(580px, calc(100vw - 24px));
    margin: 12px;
    max-height: calc(100dvh - 24px);
    border-radius: 12px;
  }
  .MuiDialogTitle-root {
    font-size: 16px;
    font-weight: 600;
    padding: 14px 18px 10px;
  }
  .MuiDialogActions-root {
    padding: 9px 14px;
    border-top: 1px solid var(--line);
    flex-wrap: wrap;
    gap: 4px;
  }
  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
`;

export const Header = styled.div`
  padding: 0 16px 8px;
  min-width: 0;
  nav {
    display: flex;
    align-items: center;
    padding-top: 7px;
    gap: 2px;
    color: var(--soft);
    overflow-x: auto;
    scrollbar-width: thin;
    font-size: 12px;
  }
  nav > * {
    flex: none;
  }
  nav button {
    max-width: 65%;
    min-width: 0;
    padding: 3px 6px;
    font-size: inherit;
    font-weight: 500;
    color: var(--accent);
  }
  nav button:disabled {
    font-weight: 600;
    color: var(--ink);
  }
  nav span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
`;

export const Contents = styled.div`
  height: clamp(155px, 42dvh, 390px);
  min-height: 90px;
  border-top: 1px solid var(--line);
  overflow: auto;
  overscroll-behavior: contain;
  overflow-wrap: anywhere;
  padding: 6px;
  ul {
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    gap: 4px;
    align-items: center;
    border-radius: 6px;
  }
  li:hover {
    background: var(--plane);
  }
  li > button:first-of-type {
    min-width: 0;
    padding: 8px 10px;
    flex: 1;
    display: flex;
    gap: 9px;
    justify-content: flex-start;
    text-align: left;
    font: 13px/1.45 var(--mono);
    border-radius: 6px;
    color: var(--ink);
  }
  li > button:disabled {
    color: var(--soft);
  }
  li button:hover,
  li button:focus-visible {
    background: var(--selected);
  }
  svg {
    color: var(--soft);
    flex: none;
    font-size: 18px;
  }
  [data-kind='directory'] svg:first-of-type,
  button:hover svg {
    color: var(--accent);
  }
  li > button:first-child > span {
    min-width: 0;
    flex: 1;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  li > button:enabled small {
    white-space: nowrap;
  }
  small {
    color: var(--soft);
    font-size: 12px;
  }
  p {
    font-size: 13px;
    color: var(--soft);
    padding: 14px;
  }
  @media (pointer: coarse) {
    li button {
      min-height: 44px;
    }
  }
`;

export const Pager = styled.div`
  margin-right: auto;
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--soft);
`;
