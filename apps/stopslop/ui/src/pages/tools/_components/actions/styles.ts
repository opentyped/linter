import styled from '@emotion/styled';

export const Layout = styled.div`
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
  align-items: start;
  @media (min-width: 1000px) {
    grid-template-columns: minmax(305px, 2fr) minmax(0, 3fr);
    &:has([data-kind], [data-compact]) {
      grid-template-columns: minmax(0, 3fr) minmax(280px, 2fr);
    }
  }
  @media (max-width: 999px) {
    &:has([data-kind], [data-compact]) {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @media (max-width: 760px) {
    grid-template-columns: minmax(0, 1fr);
  }
  details[open] > summary {
    margin-bottom: 8px;
  }
  summary {
    font-weight: 600;
    cursor: pointer;
  }
  progress {
    width: 100%;
    height: 6px;
    accent-color: var(--accent);
  }
`;

export const Runner = styled.div`
  --md-body: clamp(150px, 30vh, 360px);
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  min-width: 0;
  gap: 14px;
  background: var(--surface);
  border: 1px solid var(--line);
  padding: 18px;
  border-radius: 10px;
  overflow-wrap: anywhere;
  box-shadow: 0 2px 4px #14264204;
  @media (max-width: 760px) {
    padding: 12px;
  }
  h3 {
    font-size: 14px;
    font-weight: 650;
  }
  p,
  small,
  summary {
    color: var(--soft);
    font-size: 12px;
    white-space: pre-wrap;
  }
`;

export const Source = styled.pre`
  && {
    padding: 14px;
    border: 1px solid var(--line);
    border-radius: 8px;
    max-height: 55vh;
    background: var(--plane);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    overflow: auto;
    font: var(--editor-size)/1.7 var(--editor);
    tab-size: 2;
  }
`;

export const Row = styled.div`
  border-top: 1px solid var(--line);
  margin-top: 10px;
  padding-top: 10px;
  line-height: 1.75;
`;

export const Links = styled.div`
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 6px;
`;

export const List = styled.div`
  max-height: 50vh;
  overflow: auto;
  button {
    display: block;
    text-align: left;
    border: 0;
    background: none;
    color: inherit;
    padding: 10px;
    width: 100%;
    border-top: 1px solid var(--line);
    font: inherit;
    cursor: pointer;
    &:hover,
    &:focus-visible {
      background: var(--selected);
    }
  }
  small {
    float: right;
    text-transform: capitalize;
  }
  strong {
    color: var(--accent);
  }
`;

export const Editing = styled.div`
  display: flex;
  flex-direction: column;
  min-width: 0;
  gap: 10px;
  && > [data-kind] {
    padding: 0;
    min-height: 0;
    height: auto;
    gap: 12px;
    --md-fill: auto;
    --md-pane: auto;
    --md-body: clamp(150px, 30vh, 360px);
  }
  && > [data-kind='workflow']:has(> :nth-child(2)) {
    grid-template-columns: minmax(0, 1fr);
  }
  > [data-kind='workflow'] + div {
    flex: none;
    height: clamp(355px, 55vh, 650px);
  }
`;

export const Fields = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 12px;
`;

export const Form = Fields.withComponent('form');
