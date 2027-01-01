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
  padding: 18px 20px;
  max-width: 1080px;
  margin-inline: auto;
  gap: 16px;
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
  line-height: 1.5;
  border-radius: 10px;
  &::first-letter {
    text-transform: uppercase;
  }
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

export const Row = styled.div`
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px;
`;

export const Metadata = styled(Stack)`
  border-radius: 6px;
  padding: 10px 12px;
  background: var(--plane);
  font-size: 12px;
  color: var(--soft);
  gap: 4px;
  > div {
    gap: 4px 14px;
  }
`;

export const RequestText = styled.div`
  white-space: pre-wrap;
  line-height: 1.6;
  button {
    padding-block: 0;
    margin-inline-start: 4px;
  }
`;

export const Progress = styled.div`
  display: flex;
  align-items: center;
  gap: 12px;
  color: var(--soft);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  margin-bottom: -8px;
  progress {
    flex: 1;
    min-width: 0;
    height: 4px;
    border: 0;
    border-radius: 4px;
    overflow: hidden;
    background: var(--line);
    appearance: none;
    &::-webkit-progress-bar {
      background: var(--line);
    }
    &::-webkit-progress-value {
      background: var(--accent);
    }
    &::-moz-progress-bar {
      background: var(--accent);
    }
  }
`;

export const Stages = styled.details`
  > summary {
    font-size: 13px;
    font-weight: 500;
    padding-block: 4px;
    color: var(--soft);
    &:hover {
      color: var(--ink);
    }
  }
  > details {
    margin-top: 6px;
  }
`;

export const Current = styled(Stack)`
  > div:first-child > div:first-child {
    flex: 1 1 200px;
  }
  strong {
    display: inline-block;
    margin-top: 3px;
  }
  small {
    font-variant-numeric: tabular-nums;
  }
`;

export const Stage = styled.details`
  border: 1px solid var(--line);
  border-radius: 8px;
  > summary {
    padding: 12px 16px;
    &:hover {
      background: var(--plane);
      border-radius: 8px;
    }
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
    padding: 10px 16px 8px;
    gap: 8px;
  }
`;

export const Groups = styled.div`
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 345px), 1fr));
  gap: 12px;
  align-items: start;
  &:empty {
    display: none;
  }
`;

export const PastReview = styled.details`
  color: var(--soft);
  font-size: 12px;
  > summary {
    padding-block: 4px;
  }
`;

export const Group = styled(Stack)`
  gap: 0;
  > details,
  section details {
    font-size: 12px;
    color: var(--soft);
    summary {
      padding: 4px 0;
    }
  }
  > details {
    margin: 4px 0 0 32px;
  }
`;

export const Step = styled.section`
  position: relative;
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr);
  gap: 10px;
  align-items: start;
  font-size: 13px;
  padding-block: 7px;
  > div > strong {
    display: block;
    font-weight: 500;
    line-height: 22px;
  }
  &:has(+ section)::before {
    content: '';
    position: absolute;
    top: 31px;
    bottom: -5px;
    left: 10px;
    border-left: 1px solid var(--line);
  }
  &[data-step='pending'] {
    color: var(--soft);
    > div > strong {
      font-weight: 400;
    }
  }
  &[aria-current='step'] {
    font-size: 14px;
    > span {
      background: var(--selected);
      border-color: var(--accent);
      color: var(--accent);
    }
  }
  &[data-step='passed'] > span {
    color: light-dark(#16743f, #8fdfa8);
    background: light-dark(#eaf7ed, #153728);
    border-color: transparent;
    font-size: 15px;
  }
`;

export const Marker = styled.span`
  width: 22px;
  height: 22px;
  box-sizing: border-box;
  border-radius: 50%;
  border: 1px solid var(--line);
  display: grid;
  place-items: center;
  font-size: 11px;
  font-weight: 600;
  color: var(--soft);
  font-variant-numeric: tabular-nums;
`;

export const Entry = styled.span`
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 4px 6px;
  font-size: 13px;
  line-height: 1.45;
  font-weight: 400;
  min-width: 0;
  width: 100%;
  padding-block: 3px;
  > strong,
  > small,
  > span:not([data-state]) {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  > small,
  > span:not([data-state]) {
    grid-column: 1 / -1;
  }
  > small {
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  > span[data-state] {
    font-size: 11px;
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
  .MuiDialogContent-root[data-document] {
    display: grid;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    height: min(76dvh, 830px);
    padding: 0;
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
