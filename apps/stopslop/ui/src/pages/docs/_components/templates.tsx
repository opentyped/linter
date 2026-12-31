import styled from '@emotion/styled';
import { useCallback, useState } from 'react';

import { LibraryFrame, LibraryHeader, LibrarySidebar } from '@/_components/library';
import { Markdown } from '@/_components/markdown';
import { deleteTemplate, getTemplateComparison, type TemplateComparison } from '@/api/http';
import { templatesPath } from '@/api/routes';
import { resetToBuiltin, resourceOrigins, templateActions } from '@/api/tools';
import { draftGuard, useReplace } from '@/route';
import { useResource } from '@/store/app';

import type { Template } from '../model';
import { TemplateDialog } from './new-template';
import { TemplateRules } from './template-rules';

export function Templates({
  templates,
  requested,
  onChange,
}: {
  templates: Template[];
  requested?: string;
  onChange: (id: string, template?: Template) => void;
}) {
  const [selected, setSelected] = useState(requested);
  const replace = useReplace();
  const [busy, setBusy] = useState(false);

  function select(id: string) {
    setSelected(id);
    if (requested !== undefined) replace(templatesPath + '/' + encodeURIComponent(id));
  }

  const current = selected ? templates.find((template) => template.id === selected) : templates[0];

  function update(template?: Template) {
    if (!current) return;
    onChange(current.id, template);
    if (!template) select(templates.find((item) => item.id !== current.id)?.id ?? '');
  }

  return (
    <LibraryFrame>
      <LibrarySidebar label="Document templates">
        <TemplateDialog
          disabled={busy}
          onSaved={(template) => {
            onChange(template.id, template);
            select(template.id);
          }}
        />
        {templates.map(({ id }) => (
          <button
            type="button"
            className="docs-item"
            key={id}
            disabled={busy}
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
        <TemplateDetails key={current.id} item={current} {...{ busy, setBusy, update }} />
      )}
    </LibraryFrame>
  );
}

type DetailProps = {
  item: Template;
  busy: boolean;
  setBusy: (busy: boolean) => void;
  update: (template?: Template) => void;
};

function TemplateDetails({ item, busy, setBusy, update }: DetailProps) {
  const { id } = item;
  const [version, reload] = useState(0);
  const [failure, report] = useState('');
  const load = useCallback((signal: AbortSignal) => getTemplateComparison(id, signal), [id]);
  const { data, error } = useResource(load, version);
  const current = data?.current ?? item;

  function refresh() {
    report('');
    reload((n) => n + 1);
  }

  function saved(template?: Template) {
    update(template);
    refresh();
  }

  async function remove(source: TemplateComparison) {
    const message = source.builtin
      ? 'Discard the project override for ' + id + ' and restore the built-in version?'
      : 'Delete the project template ' + id + '?';
    if (!window.confirm(message)) return;
    setBusy(true);
    try {
      await deleteTemplate(source);
      saved(source.builtin ?? undefined);
    } catch (cause) {
      report(String(cause));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="docs-work">
      <draftGuard.UnsavedChanges dirty={false} saving={busy} />
      <LibraryHeader>
        <strong>{id}</strong>
        {data?.current && (
          <>
            <small>{resourceOrigins[data.origin]}</small>
            <TemplateDialog source={data} onSaved={saved} disabled={busy} reload={refresh} />
            {data.origin !== 'builtin' && (
              <button
                type="button"
                className="docs-btn"
                disabled={busy}
                onClick={() => void remove(data)}
              >
                {data.builtin ? resetToBuiltin : templateActions.delete}
              </button>
            )}
          </>
        )}
      </LibraryHeader>
      <Preview current={current} data={data} failure={error ?? failure} refresh={refresh} />
    </section>
  );
}

type PreviewProps = {
  current: Template;
  data?: TemplateComparison;
  failure: string;
  refresh: () => void;
};

function Preview({ current, data, failure, refresh }: PreviewProps) {
  return (
    <Details>
      {failure && (
        <div role="alert">
          {failure}
          <button type="button" className="docs-btn" onClick={refresh}>
            Reload
          </button>
        </div>
      )}
      {data?.origin === 'override' && data.builtin && (
        <Comparison builtin={data.builtin} current={current} />
      )}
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
  );
}

function Comparison({ builtin, current }: { builtin: Template; current: Template }) {
  const keys = new Set([...Object.keys(builtin), ...Object.keys(current)] as (keyof Template)[]);
  const changes = [...keys].filter(
    (key) => JSON.stringify(builtin[key]) !== JSON.stringify(current[key]),
  );
  return (
    <Differences>
      <summary>
        {templateActions.compare} ({changes.length})
      </summary>
      {!changes.length && <p>The project template matches the built-in version.</p>}
      {changes.map((key) => (
        <section key={key}>
          <b>{key.replaceAll('_', ' ')}</b>
          <div>
            <div>
              {resourceOrigins.builtin}
              <pre>{display(builtin[key])}</pre>
            </div>
            <div>
              {resourceOrigins.project}
              <pre>{display(current[key])}</pre>
            </div>
          </div>
        </section>
      ))}
    </Differences>
  );
}

function display(value: Template[keyof Template]) {
  if (Array.isArray(value)) return value.join('\n') || 'None';
  return value == null || value === '' ? 'None' : String(value);
}

function dependencies({ min_files: min, max_files: max, folder_allowed: folders }: Template) {
  if (!max) return folders ? 'Directories only' : 'None';
  if (!min && folders) return 'Optional files and directories (up to ' + String(max) + ' files)';
  if (min === 1 && max === 1 && !folders) return 'Exactly one file';
  return (
    (min === max ? String(min) : String(min) + '–' + String(max)) +
    ' files' +
    (folders ? ' and optional directories' : '')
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
        <dd>{dependencies(template)}</dd>
      </div>
      <div>
        <dt>Required sections</dt>
        <dd>{sections.length ? sections.join(' → ') : 'None'}</dd>
      </div>
    </Facts>
  );
}

const Differences = styled.details`
  margin-bottom: 14px;
  summary {
    color: var(--docs-blue);
    cursor: pointer;
    font-weight: 500;
  }
  section {
    margin-top: 12px;
  }
  b {
    text-transform: capitalize;
  }
  section > div {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 240px), 1fr));
    gap: 12px;
    color: var(--soft);
  }
  pre {
    margin: 4px 0;
    padding: 8px;
    white-space: pre-wrap;
    color: var(--ink);
    background: var(--plane);
    border-radius: 6px;
  }
`;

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
