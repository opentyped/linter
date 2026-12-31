import styled from '@emotion/styled';

export const Form = styled.form`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 16px;
  padding: 8px 0 0;
  &.inline {
    padding: 18px 14px 12px;
    background: var(--plane);
    .MuiOutlinedInput-root {
      background: var(--surface);
    }
  }
  .actions {
    display: flex;
    justify-content: space-between;
  }
`;

export const Row = styled.div`
  display: flex;
  gap: 16px 12px;
  flex-wrap: wrap;
  .MuiFormControl-root {
    flex: 1 1 152px;
    min-width: 0;
  }
  .MuiFormControlLabel-root {
    margin: 0;
  }
`;
