import styled from '@emotion/styled';

export const Section = styled.section`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 9px;
  padding: 16px;
  overflow-wrap: anywhere;
  & + & {
    border-top: 1px solid var(--line);
  }
  h3 {
    font-weight: 650;
    font-size: 13px;
  }
  small {
    font-size: 12px;
    color: var(--soft);
  }
  details summary {
    cursor: pointer;
  }
  p {
    white-space: pre-wrap;
    line-height: 1.55;
  }
  ol {
    padding-left: 24px;
  }
  li {
    margin: 5px 0;
  }
  li::marker {
    color: var(--soft);
  }
  dl {
    display: grid;
    grid-template-columns: minmax(55px, auto) minmax(0, 1fr);
    gap: 6px 12px;
  }
  dt {
    color: var(--soft);
  }
  dd {
    margin: 0;
  }
  code {
    font-size: 12px;
  }
  a {
    color: var(--accent);
    text-decoration: none;
    &:hover {
      text-decoration: underline;
    }
  }
  a svg,
  button svg {
    font-size: 16px;
    vertical-align: text-bottom;
    margin-right: 4px;
  }
  blockquote {
    padding: 10px 12px;
    border-radius: 0 6px 6px 0;
    background: var(--plane);
    border-left: 3px solid color-mix(in srgb, var(--accent) 45%, transparent);
    footer {
      display: flex;
      align-items: baseline;
      justify-content: space-between;
      flex-wrap: wrap;
      gap: 6px;
      margin-top: 9px;
    }
  }
  .code-link {
    display: grid;
    gap: 3px;
  }
`;
