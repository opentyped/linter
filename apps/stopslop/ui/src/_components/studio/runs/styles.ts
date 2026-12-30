import styled from '@emotion/styled';
import { Dialog } from '@mui/material';

export const Stack = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 12px;
  min-width: 0;
  overflow-wrap: anywhere;
  font-size: 14px;
  line-height: 1.5;
  small {
    color: var(--soft);
    font-size: 12px;
  }
  button.MuiButton-root {
    white-space: normal;
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  summary {
    cursor: pointer;
  }
  code {
    font-size: 12px;
    user-select: all;
  }
`;

export const Body = styled(Stack)`
  padding: 14px 20px;
  @media (max-width: 760px) {
    padding: 10px;
  }
`;

export const Text = styled.pre`
  margin: 0;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  padding: 12px;
  font-size: 13px;
  line-height: 1.55;
  background: var(--plane);
  border-radius: 6px;
  max-height: 50vh;
  overflow: auto;
  tab-size: 4;
`;

export const State = styled.span`
  display: inline-block;
  padding: 1px 7px;
  border-radius: 4px;
  font-size: 12px;
  font-weight: 500;
  background: var(--plane);
  color: var(--soft);
  &[data-state='complete'],
  &[data-state='passed'],
  &[data-state='applied'] {
    background: light-dark(#e2f8e9, #153728);
    color: light-dark(#10552e, #baf5ce);
  }
  &[data-state='active'],
  &[data-state='ready'],
  &[data-state='review'] {
    background: var(--selected);
    color: var(--accent);
  }
  &[data-state='blocked'],
  &[data-state='conflict'],
  &[data-state='rejected'] {
    color: var(--mui-palette-error-main, #c94343);
  }
`;

export const Stage = styled.details`
  border: 1px solid var(--line);
  border-radius: 8px;
  > summary {
    padding: 10px 12px;
    &::marker {
      color: var(--soft);
    }
    > * {
      margin-right: 10px;
    }
  }
  &[open] > summary {
    border-bottom: 1px solid var(--line);
  }
  > div {
    padding: 10px 12px;
  }
`;

export const Groups = styled.div`
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 310px), 1fr));
  gap: 12px;
  align-items: start;
`;

export const Group = styled(Stack)`
  border-left: 3px solid var(--line);
  padding: 2px 10px;
  > details,
  section details {
    font-size: 12px;
    color: var(--soft);
    summary {
      padding: 3px 0;
    }
  }
  gap: 6px;
  &[data-live='true'] {
    border-color: var(--accent);
  }
  > section {
    border-top: 1px solid var(--line);
    padding-top: 6px;
  }
`;

export const Entry = styled.span`
  display: grid;
  gap: 3px;
  min-width: 0;
  width: 100%;
  > span,
  > small {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
`;

export const NumberTag = styled.small`
  color: var(--soft);
  font-size: 12px;
  font-weight: 400;
  code {
    user-select: all;
  }
`;

export const Review = styled(Dialog)`
  .MuiDialog-paper {
    width: calc(100% - 32px);
    max-width: min(1060px, 100%);
    max-height: calc(100% - 32px);
    margin: 16px;
    overflow-wrap: anywhere;
  }
  .MuiDialog-paperWidthMd {
    max-width: 760px;
  }
  .MuiDialogTitle-root {
    padding: 12px 18px;
    font-size: 17px;
  }
  .MuiDialogContent-root {
    padding: 12px 18px;
  }
  .MuiAlert-root {
    padding-block: 0;
  }
  .MuiDialogActions-root {
    gap: 6px;
    flex-wrap: wrap;
  }
  @media (max-width: 600px) {
    .MuiDialog-paper {
      margin: 6px;
      width: calc(100% - 12px);
      max-height: calc(100% - 12px);
    }
    .MuiDialogTitle-root,
    .MuiDialogContent-root {
      padding: 10px;
    }
  }
`;
