import { css } from '@emotion/react';
import styled from '@emotion/styled';

export const Root = styled.div`
  min-width: 0;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: 10px;
  overflow: hidden;
  box-shadow: 0 2px 6px #17284705;
  & :where(button:not(.MuiButtonBase-root)) {
    font: inherit;
    border: none;
    padding: 0;
    background: none;
    color: inherit;
    cursor: pointer;
    &:hover {
      color: var(--accent);
    }
  }
  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
`;

const row = css`
  display: flex;
  align-items: center;
  gap: 9px;
  min-width: 0;
`;

const muted = css`
  color: var(--soft);
  font-size: 12px;
`;

export const Form = styled.form`
  padding: 14px 16px 9px;
  @media (max-width: 810px) {
    padding: 9px;
  }
  details input {
    font: inherit;
    min-width: 0;
    color: inherit;
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 8px 11px;
    background: var(--plane);
    height: 37px;
    &:focus {
      outline: 2px solid var(--accent);
      outline-offset: -1px;
      background: var(--surface);
    }
  }
  details label {
    ${muted}
    input {
      width: 66px;
      height: 26px;
      padding: 3px 6px;
      margin-left: 4px;
    }
  }
`;

export const Fields = styled.div`
  ${row}
  align-items: flex-start;
  > :first-child {
    flex: 1;
    min-width: 0;
  }
  > :nth-child(2):not(button) {
    width: clamp(180px, 30%, 500px);
  }
  @media (max-width: 810px) {
    flex-wrap: wrap;
    > :first-child {
      flex-basis: 100%;
    }
    > :nth-child(2):not(button) {
      flex: 1;
    }
  }
`;

export const Primary = styled.button`
  && {
    padding: 0 21px;
    background: var(--accent);
    color: var(--surface);
    font-weight: 600;
    text-transform: capitalize;
    border-radius: 6px;
    height: 37px;
    &:hover {
      filter: brightness(0.92);
      color: var(--surface);
    }
    &:disabled {
      opacity: 0.55;
    }
  }
`;

export const Row = styled.div`
  ${row}
  margin-top: 7px;
  flex-wrap: wrap;
  gap: 4px 16px;
  > span:first-child {
    ${muted}
    margin-right:auto;
  }
`;

export const Options = styled.details`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px 12px;
  label {
    display: inline-flex;
    align-items: center;
    margin-inline-end: 8px;
  }
  small {
    display: block;
    margin-top: 5px;
    color: var(--soft);
  }
  summary {
    ${muted} padding: 4px 0;
    cursor: pointer;
  }
`;

const strip = css`
  padding: 6px 14px;
  border-top: 1px solid var(--line);
`;

export const Message = styled.p`
  ${strip}
  ${muted}
`;

export const Batch = styled.div`
  ${row}
  ${strip}
  flex-wrap: wrap;
  background: var(--selected);
  gap: 4px;
  strong {
    margin-right: auto;
  }
  button {
    text-transform: capitalize;
  }
`;

const breadcrumbs = css`
  ${row}
  overflow: auto;
  gap: 4px;
  scrollbar-width: thin;
  button {
    white-space: nowrap;
    flex: none;
    max-width: 240px;
    text-overflow: ellipsis;
    overflow: hidden;
    ${muted}
  }
  button + button::before {
    content: '/';
    margin-right: 5px;
    color: var(--edge);
  }
`;

export const Trail = styled.div`
  ${row}
  ${strip}
  nav {
    ${breadcrumbs}
    flex: 1;
    strong {
      overflow-wrap: anywhere;
      font-size: 13px;
    }
    button:disabled {
      font-weight: 600;
      color: var(--ink);
      cursor: default;
    }
  }
  @media (max-width: 810px) {
    flex-wrap: wrap;
    justify-content: space-between;
    nav {
      order: 2;
      flex-basis: 100%;
    }
  }
`;

export const Path = styled.div`
  ${breadcrumbs}
  flex-wrap: wrap;
  padding: 8px 13px;
  position: sticky;
  top: 0;
  background: var(--plane);
  border-block: 1px solid var(--line);
  z-index: 1;
  button:last-child {
    font-weight: 650;
    color: var(--ink);
  }
`;

export const Body = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  border-top: 1px solid var(--line);
  &[data-split='true'] {
    grid-template-columns: minmax(240px, min(30%, 490px)) minmax(0, 1fr);
    @media (max-width: 810px) {
      grid-template-columns: minmax(0, 1fr);
      > div:first-of-type {
        max-height: 155px;
      }
    }
  }
`;

const Pane = styled.div`
  overflow: auto;
  max-height: max(320px, calc(100dvh - 205px));
  overscroll-behavior: contain;
`;

export const Reader = styled(Pane)`
  &:not(:first-child) {
    border-left: 1px solid var(--line);
  }
  @media (max-width: 810px) {
    border-left: none;
  }
`;

export const List = styled(Pane)`
  container-type: inline-size;
  > div + div {
    border-top: 1px solid var(--line);
  }
`;

export const Heading = styled.div`
  ${muted}
  padding: 8px 13px;
`;

export const Signature = styled.div`
  ${row}
  padding: 0 12px;
  &:hover {
    background: var(--plane);
  }
  &[data-active='true'] {
    background: var(--selected);
    box-shadow: inset 3px 0 var(--accent);
  }
  input {
    accent-color: var(--accent);
    cursor: pointer;
    flex: none;
  }
  & + & {
    border-top: 1px solid var(--line);
  }
  @container (max-width: 400px) {
    padding-inline: 7px;
    gap: 5px;
  }
  @media (max-width: 810px) {
    gap: 5px;
  }
`;

export const Link = styled.button`
  && {
    ${row}
    text-align: left;
    flex: 1;
    overflow-wrap: anywhere;
    font: var(--editor-size)/1.55 var(--editor);
    color: var(--accent);
    gap: 8px;
    min-height: 36px;
    padding-block: 6px;
  }
  svg {
    flex: none;
  }
  span {
    min-width: 0;
  }
  &:hover {
    text-decoration: underline;
  }
`;

export const FileActions = styled.div`
  display: flex;
  gap: 3px;
  flex-wrap: wrap;
  button.MuiButton-root {
    font-size: 11px;
    padding: 3px 5px;
    min-width: 0;
  }
`;

export const Copy = styled.button`
  svg {
    display: block;
    font-size: 15px;
    color: var(--soft);
  }
  &:hover svg {
    color: var(--accent);
  }
`;

export const Role = styled.span`
  font-size: 11px;
  line-height: 1.6;
  padding: 0 6px;
  border-radius: 4px;
  background: var(--plane);
  color: var(--soft);
  &:is([data-role='selected'], [data-role='match'], [data-role='directory']) {
    background: var(--selected);
    color: var(--accent);
  }
  &:is([data-role='test'], [data-role='consumer'], [data-role='dependency']) {
    color: var(--layer-6);
  }
`;

export const Item = styled.div`
  & + & {
    border-top: 1px solid var(--line);
  }
`;

export const Annotations = styled.ul`
  padding: 6px 12px 6px 34px;
  background: var(--selected);
  font-size: 12px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  li::marker {
    color: var(--accent);
  }
`;

export const Location = styled.div`
  ${row}
  padding: 5px 12px;
  gap: 3px;
  span {
    font-size: 11px;
    line-height: 1.5;
    color: var(--soft);
    margin-right: auto;
    overflow-wrap: anywhere;
    user-select: all;
  }
  .MuiButton-root {
    min-width: 0;
    font-size: 11px;
  }
  flex-wrap: wrap;
`;
