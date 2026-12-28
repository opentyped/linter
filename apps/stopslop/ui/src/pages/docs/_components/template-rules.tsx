import styled from '@emotion/styled';

import type { Template } from '../model';

export function TemplateRules({
  template,
  preview = false,
}: {
  template: Partial<Pick<Template, 'rules' | 'example'>>;
  preview?: boolean;
}) {
  const { rules = [], example } = template;
  if (!rules.length && !example) return null;
  return (
    <Guide open={preview}>
      <summary>
        {rules.length > 0 && `Writing rules (${rules.length})`}
        {example && (rules.length ? ' · Example' : 'Example')}
      </summary>
      {rules.length > 0 && (
        <ul>
          {rules.map((rule) => (
            <li key={rule}>{rule}</li>
          ))}
        </ul>
      )}
      {example && <pre>{example}</pre>}
    </Guide>
  );
}

const Guide = styled.details`
  overflow-wrap: anywhere;
  summary {
    color: var(--docs-blue);
    cursor: pointer;
    font-weight: 500;
  }
  ul,
  pre {
    margin: 6px 0 0;
    max-height: 10em;
    overflow: auto;
  }
  ul {
    padding-left: 20px;
  }
  pre {
    font-size: 12px;
  }
`;
