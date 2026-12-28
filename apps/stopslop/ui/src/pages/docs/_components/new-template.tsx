import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import Button from '@mui/material/Button';
import { type SubmitEvent, useRef, useState } from 'react';

import { Loading } from '@/_components/loading';
import { Markdown } from '@/_components/markdown';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { createTemplate } from '@/api/http';
import { draftGuard } from '@/route';

import { sectionNames, type Template } from '../model';

type Props = { onCreated: (template: Template) => void };

type State = 'open' | 'dirty' | 'saving';
const maxChars = 100000;

export function NewTemplate({ onCreated }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [state, setState] = useState<State>();
  const saving = state === 'saving';
  const dirty = state === 'dirty';

  function cancel() {
    if (!saving && draftGuard.canLeave(dirty)) dialog.current?.close();
  }

  return (
    <>
      <draftGuard.UnsavedChanges dirty={dirty} saving={saving} />
      <Button
        size="small"
        variant="outlined"
        startIcon={<Add />}
        onClick={() => {
          setState('open');
          dialog.current?.showModal();
        }}
      >
        New template
      </Button>
      <Modal
        ref={dialog}
        aria-labelledby="new-template-title"
        onClose={() => {
          setState(undefined);
        }}
        onCancel={(event) => {
          event.preventDefault();
          cancel();
        }}
      >
        {state && (
          <TemplateForm
            {...{ cancel, saving, setState }}
            onCreated={(template) => {
              onCreated(template);
              dialog.current?.close();
            }}
          />
        )}
      </Modal>
    </>
  );
}

type FormProps = Props & { cancel: () => void; saving: boolean; setState: (state: State) => void };

function metadataChanged(form: HTMLFormElement) {
  const data = new FormData(form);
  return (
    !!data.get('id') ||
    !!data.get('purpose') ||
    !!data.get('rules') ||
    data.get('limit') !== String(maxChars)
  );
}

function writingRules(data: FormData) {
  const rules = (data.get('rules') as string).split(/\r?\n/).map(trimWhitespace).filter(Boolean);
  if (rules.length > 100) return 'Use at most 100 writing rules.';
  if (new Set(rules).size !== rules.length) return 'Remove duplicate writing rules.';
  if (rules.some((rule) => Array.from(rule).length > 1000))
    return 'Limit each writing rule to 1,000 characters.';
  return rules;
}

function TemplateForm({ onCreated, cancel, saving, setState }: FormProps) {
  const form = useRef<HTMLFormElement>(null);
  const [starter, edit] = useState('');
  const [error, report] = useState('');

  function changed(text: string) {
    if (!form.current || saving) return;
    report('');
    setState(text || metadataChanged(form.current) ? 'dirty' : 'open');
  }

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (saving) return;
    const data = new FormData(event.currentTarget);
    const rules = writingRules(data);
    if (typeof rules === 'string') {
      report(rules);
      return;
    }
    setState('saving');
    report('');
    try {
      const template = await createTemplate({
        id: (data.get('id') as string).trim(),
        description: (data.get('purpose') as string).trim(),
        max_chars: Number(data.get('limit')),
        starter,
        sections: data.getAll('section').map(String),
        ...(rules.length ? { rules } : {}),
      });
      onCreated(template);
    } catch (cause) {
      report(String(cause));
      setState('dirty');
    }
  }

  return (
    <form
      ref={form}
      onChange={() => {
        changed(starter);
      }}
      onSubmit={(event) => void submit(event)}
    >
      <h2 id="new-template-title">New template</h2>
      <main aria-busy={saving}>
        <Metadata disabled={saving} />
        <Markdown
          label="Starter text"
          value={starter}
          onChange={(text) => {
            edit(text);
            changed(text);
          }}
          readOnly={saving}
        />
        <Sections starter={starter} disabled={saving} />
      </main>
      <footer>
        {saving && <Loading label="Creating template…" inline />}
        {error && <span role="alert">{error}</span>}
        <Button disabled={saving} onClick={cancel}>
          Cancel
        </Button>
        <Button variant="contained" type="submit" disabled={saving}>
          Create template
        </Button>
      </footer>
    </form>
  );
}

function Metadata({ disabled }: { disabled: boolean }) {
  return (
    <Fields disabled={disabled}>
      <label>
        Template ID
        <input name="id" autoFocus required pattern=".*\S.*" placeholder="release-plan" />
      </label>
      <label>
        Description
        <input name="purpose" required pattern=".*\S.*" placeholder="When to use this template" />
      </label>
      <label>
        Maximum characters
        <input type="number" name="limit" required min={1} max={maxChars} defaultValue={maxChars} />
      </label>
      <label>
        <span>
          Writing rules{' '}
          <small>Optional · One per line, up to 100 rules of 1,000 characters each</small>
        </span>
        <textarea name="rules" rows={2} />
      </label>
    </Fields>
  );
}

// Keep the controls in source order so FormData preserves it regardless of click order.
function Sections({ starter, disabled }: { starter: string; disabled: boolean }) {
  const names = sectionNames(starter);
  return (
    <fieldset disabled={disabled}>
      <legend>Require these sections</legend>
      {names.length ? (
        names.map((name) => (
          <label key={name}>
            <input type="checkbox" name="section" value={name} />
            {name}
          </label>
        ))
      ) : (
        <small>
          Add ## headings to choose which sections documents must include, in order. Starter
          sections can be empty.
        </small>
      )}
    </fieldset>
  );
}

const Modal = styled.dialog`
  width: min(960px, 94vw);
  max-height: 92dvh;
  padding: 0;
  color: var(--ink);
  background: var(--surface);
  border: 1px solid var(--edge);
  border-radius: 14px;
  box-shadow: 0 18px 70px #0003;
  &::backdrop {
    background: rgb(12 22 42 / 42%);
  }
  form {
    display: flex;
    flex-direction: column;
    max-height: 91dvh;
  }
  h2 {
    margin: 0;
    padding: 18px 22px 12px;
    font-size: 18px;
  }
  main {
    --md-body: clamp(185px, 34dvh, 420px);
    overflow: auto;
    padding: 4px 22px 16px;
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 18px;
    padding: 0;
    margin: 14px 0 0;
    border: none;
    min-width: 0;
  }
  legend {
    font-weight: 600;
    padding: 0 0 5px;
  }
  small {
    color: var(--soft);
    font-size: 12px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow-wrap: anywhere;
  }
  input {
    margin: 0;
    accent-color: var(--template-blue);
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: end;
    gap: 10px;
    padding: 12px 22px;
    border-top: 1px solid var(--line);
    flex-wrap: wrap;
  }
  [role='alert'] {
    margin-right: auto;
    color: light-dark(#b42318, #ffaaa2);
    overflow-wrap: anywhere;
  }
`;

const Fields = styled.fieldset`
  && {
    margin: 0 0 16px;
    gap: 12px;
  }
  label {
    flex: 1 1 145px;
    min-width: 0;
    flex-direction: column;
    align-items: stretch;
    font-weight: 600;
  }
  label:nth-child(2) {
    flex: 3 1 240px;
  }
  label:last-child {
    flex-basis: 100%;
  }
  textarea {
    resize: vertical;
  }
  input,
  textarea {
    padding: 8px 10px;
    background: transparent;
    color: inherit;
    font: inherit;
    font-weight: 400;
    border: 1px solid var(--edge);
    border-radius: 6px;
    min-width: 0;
  }
  input:focus,
  textarea:focus {
    outline: 2px solid var(--template-blue);
  }
`;
