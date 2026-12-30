import styled from '@emotion/styled';

export const ToolPage = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  &.document-tool {
    height: 100%;
    grid-template-rows: minmax(0, 1fr);
    &:has(> :nth-child(2)) {
      grid-template-rows: auto minmax(0, 1fr);
    }
  }
  &.sheet {
    padding: 14px 20px;
    @media (max-width: 810px) {
      padding: 10px;
    }
  }
`;

export const ToolGroup = styled.div`
  button[aria-expanded='true'] svg {
    transform: rotate(90deg);
  }
  button[data-active='true'] {
    color: var(--accent);
  }
  > div {
    border-left: 1px solid var(--line);
    margin: 0 0 4px 18px;
    padding-left: 12px;
  }
  && a.MuiButton-root {
    font-size: 12.5px;
    min-height: 29px;
    padding-block: 4px;
    overflow-wrap: anywhere;
    &:not([aria-current], :hover) {
      color: var(--soft);
    }
  }
  @media (pointer: coarse) {
    && a.MuiButton-root {
      min-height: 40px;
    }
  }
`;

export const Checkout = styled.div`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  padding: 8px 14px;
  font-size: 13px;
  overflow-wrap: anywhere;
  summary {
    cursor: pointer;
    color: var(--accent);
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 12px;
  }
`;
