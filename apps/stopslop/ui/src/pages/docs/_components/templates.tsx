import styled from '@emotion/styled';
import { useState } from 'react';

import { LibraryFrame, LibraryHeader, LibrarySidebar } from '@/_components/library';
import { Markdown } from '@/_components/markdown';
import { templatesPath } from '@/api/routes';
import { useReplace } from '@/route';

import type { Template } from '../model';
import { NewTemplate } from './new-template';
import { TemplateRules } from './template-rules';

export function Templates({
  templates,
  requested,
  onCreated,
}: {
  templates: Template[];
  requested?: string;
  onCreated: (template: Template) => void;
}) {
  const [selected, setSelected] = useState(requested);
  const replace = useReplace();

  function select(id: string) {
    setSelected(id);
    if (requested !== undefined) replace(templatesPath + '/' + encodeURIComponent(id));
  }

  const current = selected ? templates.find((template) => template.id === selected) : templates[0];

  return (
    <LibraryFrame>
      <LibrarySidebar label="Document templates">
        <NewTemplate
          onCreated={(template) => {
            onCreated(template);
            select(template.id);
          }}
        />
        {templates.map(({ id }) => (
          <button
            type="button"
            className="docs-item"
            key={id}
            aria-pressed={current?.id === id}
            onClick={() => {
              select(id);
            }}
          >
            {id}
          </button>
        ))}
      </LibrarySidebar>
      {!current ? (
        <Empty role="status">{selected ? 'Template not found.' : 'No templates available.'}</Empty>
      ) : (
        <section className="docs-work" key={current.id}>
          <LibraryHeader>
            <strong>{current.id}</strong>
          </LibraryHeader>
          <Details>
            <p>{current.description}</p>
            <Limits template={current} />
            <TemplateRules template={current} preview />
            <Sample>
              <Markdown
                label={current.starter ? 'Starter Markdown' : 'Starter Markdown · Blank document'}
                value={current.starter}
                readOnly
                onChange={() => undefined}
              />
            </Sample>
          </Details>
        </section>
      )}
    </LibraryFrame>
  );
}

function Limits({ template }: { template: Template }) {
  const { sections } = template;
  return (
    <Facts>
      <div>
        <dt>Structure</dt>
        <dd>{template.shape === 'entities' ? 'Entities table' : 'Markdown sections'}</dd>
      </div>
      <div>
        <dt>Character limit</dt>
        <dd>{template.max_chars.toLocaleString()}</dd>
      </div>
      <div>
        <dt>Depends on</dt>
        <dd>{template.id === 'note' ? 'Exactly one file' : 'Optional files and directories'}</dd>
      </div>
      <div>
        <dt>Required sections</dt>
        <dd>{sections.length ? sections.join(' → ') : 'None'}</dd>
      </div>
    </Facts>
  );
}

const Empty = styled.p`
  padding: 20px;
  color: var(--soft);
`;

const Details = styled.div`
  padding: 16px 20px;
  overflow-wrap: anywhere;
  > p {
    margin: 3px 0 16px;
    color: var(--soft);
  }
`;

const Facts = styled.dl`
  display: flex;
  flex-wrap: wrap;
  gap: 12px 32px;
  margin: 0 0 18px;
  padding: 12px 0;
  border-block: 1px solid var(--line);
  dt {
    color: var(--soft);
    font-size: 12px;
  }
  dd {
    margin: 2px 0 0;
    font-weight: 500;
  }
`;

const Sample = styled.div`
  margin-top: 16px;
  > div {
    --md-height: max(290px, calc(100dvh - 300px));
  }
`;
