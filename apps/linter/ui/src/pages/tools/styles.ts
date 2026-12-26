import styled from "@emotion/styled";

export const ToolPage = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  &.document-tool {
    height: 100%;
    grid-template-rows: auto minmax(0, 1fr);
    > :nth-child(2) {
      border: 1px solid var(--line);
      border-radius: 9px;
    }
  }
  margin: auto;
  max-width: none;
  padding: 14px 20px;
  gap: 14px;
  @media (max-width: 810px) {
    padding: 10px;
    gap: 10px;
  }
`;

export const ToolStrip = styled.div`
  display: grid;
  grid-template-columns: 150px minmax(0, 1fr);
  align-items: center;
  gap: 14px;
  .MuiTabs-root {
    border-bottom: 1px solid var(--line);
  }
  .MuiTab-root {
    min-width: 72px;
    padding: 8px 13px;
  }
  @media (max-width: 810px) {
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
  }
`;
