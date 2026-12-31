import styled from '@emotion/styled';

export const Filters = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(100px, 36%);
  gap: 8px;
`;

export const Summary = styled.div`
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  margin-block: 4px;
  color: var(--soft);
  font-size: 12px;
`;

export const Matches = styled.div`
  height: clamp(120px, 32dvh, 256px);
  overflow: auto;
  border: 1px solid var(--line);
  border-radius: 6px;
  scrollbar-width: thin;
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 6px 10px;
    cursor: pointer;
  }
  label + label {
    border-top: 1px solid var(--line);
  }
  label:hover,
  label:focus-within {
    background: var(--control-hover);
  }
  input {
    flex: none;
    accent-color: var(--button-bg);
    cursor: inherit;
  }
  small {
    margin-left: auto;
    max-width: 46%;
    text-align: right;
    font-size: 12px;
    color: var(--soft);
  }
  p {
    padding: 16px;
    text-align: center;
    color: var(--soft);
  }
`;
