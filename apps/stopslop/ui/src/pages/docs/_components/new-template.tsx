import Add from '@mui/icons-material/Add';
import Button from '@mui/material/Button';
import { type SubmitEvent, useId, useLayoutEffect, useRef, useState } from 'react';

import { Loading } from '@/_components/loading';
import { Markdown } from '@/_components/markdown';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { ApiError, createTemplate, putTemplate, type TemplateComparison } from '@/api/http';
import { templateActions } from '@/api/tools';
import { draftGuard } from '@/route';

import { sectionNames, staleRevision, type Template } from '../model';
import { Fields, TemplateModal } from '../styles';

type Props = {
  disabled?: boolean;
  source?: TemplateComparison;
  reload?: () => void;
  onSaved: (template: Template) => void;
};

type State = 'open' | 'dirty' | 'saving';
const maxChars = 100000;

export function TemplateDialog({ source, onSaved, disabled, reload }: Props) {
  const title = useId();
  const dialog = useRef<HTMLDialogElement>(null);
  const [state, setState] = useState<State>();
  const saving = state === 'saving';
  const dirty = state === 'dirty';

  function cancel() {
    if (saving || !draftGuard.canLeave(dirty)) return;
    dialog.current?.close();
    if (dirty) reload?.();
  }

  return (
    <>
      <draftGuard.UnsavedChanges dirty={dirty} saving={saving} />
      <Button
        size="small"
        disabled={disabled}
        variant={source ? 'text' : 'outlined'}
        startIcon={source ? undefined : <Add />}
        onClick={() => {
          setState('open');
          dialog.current?.showModal();
        }}
      >
        {source ? templateActions.edit : 'New template'}
      </Button>
      <TemplateModal
        ref={dialog}
        aria-labelledby={title}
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
            {...{ source, title, cancel, saving, setState }}
            onSaved={(template) => {
              onSaved(template);
              dialog.current?.close();
            }}
          />
        )}
      </TemplateModal>
    </>
  );
}

type FormProps = Props & {
  title: string;
  cancel: () => void;
  saving: boolean;
  setState: (state: State) => void;
};

function writingRules(data: FormData) {
  const rules = (data.get('rules') as string).split(/\r?\n/).map(trimWhitespace).filter(Boolean);
  if (rules.length > 100) return 'Use at most 100 writing rules.';
  if (new Set(rules).size !== rules.length) return 'Remove duplicate writing rules.';
  if (rules.some((rule) => Array.from(rule).length > 1000))
    return 'Limit each writing rule to 1,000 characters.';
  return rules;
}

async function saveTemplate(data: FormData, starter: string, source: Props['source']) {
  const rules = writingRules(data);
  if (typeof rules === 'string') throw new Error(rules);
  const fields = {
    id: (data.get('id') as string).trim(),
    description: (data.get('purpose') as string).trim(),
    max_chars: Number(data.get('limit')),
    starter,
    sections: data.getAll('section').map(String),
  };
  if (!source) return createTemplate({ ...fields, ...(rules.length ? { rules } : {}) });

  const entities = data.get('shape') === 'entities';
  const example = data.get('example') as string;
  const saved = await putTemplate({
    revision: source.revision,
    template: {
      ...fields,
      shape: entities ? 'entities' : 'sections',
      sections: entities ? ['Entities'] : fields.sections,
      rules,
      min_files: Number(data.get('min_files')),
      max_files: Number(data.get('max_files')),
      folder_allowed: data.has('folder_allowed'),
      ...(example.trim() ? { example } : {}),
    },
  });
  return saved.current;
}

function failureMessage(cause: unknown) {
  if (cause instanceof ApiError && cause.reason === staleRevision)
    return 'This template changed. Copy your edits, then cancel to load the latest version.';
  return cause instanceof ApiError || !(cause instanceof Error) ? String(cause) : cause.message;
}

function TemplateForm({ source, title, onSaved, cancel, saving, setState }: FormProps) {
  const current = source?.current;
  const initialStarter = current?.starter ?? '';
  const [starter, edit] = useState(initialStarter);
  const starterChanged = starter !== initialStarter;
  const [error, report] = useState('');
  const form = useRef<HTMLFormElement>(null);
  const initial = useRef<string | null>(null);
  const [revision, refresh] = useState(0);

  // Compare after rendering so section checkboxes reflect the latest starter and shape.
  useLayoutEffect(() => {
    if (saving || !form.current) return;
    if (starterChanged) {
      setState('dirty');
      return;
    }
    const fields = JSON.stringify([...new FormData(form.current)]);
    initial.current ??= fields;
    setState(fields === initial.current ? 'open' : 'dirty');
  }, [revision, saving, setState, starterChanged]);

  function changed() {
    if (error) report('');
    if (!starterChanged) refresh((value) => value + 1);
  }

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (saving) return;
    const data = new FormData(event.currentTarget);
    setState('saving');
    report('');
    try {
      onSaved(await saveTemplate(data, starter, source));
    } catch (cause) {
      report(failureMessage(cause));
      setState('dirty');
    }
  }

  return (
    <form ref={form} onChange={changed} onSubmit={(event) => void submit(event)}>
      <h2 id={title}>{current ? 'Edit ' + current.id : 'New template'}</h2>
      <TemplateFields
        {...{ source, starter, saving }}
        onChange={(text) => {
          edit(text);
          report('');
        }}
      />
      <footer>
        {saving && <Loading label={current ? 'Saving template…' : 'Creating template…'} inline />}
        {error && <span role="alert">{error}</span>}
        <Button disabled={saving} onClick={cancel}>
          Cancel
        </Button>
        <Button variant="contained" type="submit" disabled={saving}>
          {current ? 'Save template' : templateActions.create}
        </Button>
      </footer>
    </form>
  );
}

type FieldProps = Pick<FormProps, 'source' | 'saving'> & {
  starter: string;
  onChange: (text: string) => void;
};

function TemplateFields({ source, starter, saving, onChange }: FieldProps) {
  const current = source?.current;
  const [entities, setEntities] = useState(current?.shape === 'entities');
  return (
    <main aria-busy={saving}>
      {source?.origin === 'builtin' && (
        <p>Saving creates a project override. You can restore the built-in version later.</p>
      )}
      <Metadata disabled={saving} current={current} />
      {current && <Constraints {...{ current, saving, setEntities }} />}
      <Markdown label="Starter text" value={starter} onChange={onChange} readOnly={saving} />
      {entities ? (
        <small>Include an Entities table with Entity, Definition and Parts columns.</small>
      ) : (
        <Sections starter={starter} disabled={saving} required={current?.sections} />
      )}
      {current && (
        <Fields disabled={saving}>
          <label>
            Example Markdown <small>Optional · Must satisfy the template</small>
            <textarea name="example" rows={4} defaultValue={current.example ?? ''} />
          </label>
        </Fields>
      )}
    </main>
  );
}

function Metadata({ disabled, current }: { disabled: boolean; current?: Template }) {
  return (
    <Fields disabled={disabled}>
      <label>
        Template ID
        <input
          name="id"
          autoFocus={!current}
          readOnly={!!current}
          defaultValue={current?.id}
          required
          pattern="[a-zA-Z0-9][a-zA-Z0-9_\-]{0,63}"
          placeholder="release-plan"
        />
      </label>
      <label>
        Description
        {current ? (
          <textarea name="purpose" rows={2} defaultValue={current.description} required />
        ) : (
          <input name="purpose" required pattern=".*\S.*" placeholder="When to use this template" />
        )}
      </label>
      <label>
        Maximum characters
        <input
          type="number"
          name="limit"
          required
          min={1}
          max={maxChars}
          defaultValue={current?.max_chars ?? maxChars}
        />
      </label>
      <label>
        <span>
          Writing rules{' '}
          <small>Optional · One per line, up to 100 rules of 1,000 characters each</small>
        </span>
        <textarea name="rules" rows={2} defaultValue={current?.rules.join('\n')} />
      </label>
    </Fields>
  );
}

type ConstraintProps = {
  current: Template;
  saving: boolean;
  setEntities: (entities: boolean) => void;
};

function Constraints({ current, saving, setEntities }: ConstraintProps) {
  return (
    <Fields disabled={saving}>
      <label>
        Structure
        <select
          name="shape"
          defaultValue={current.shape}
          onChange={(event) => {
            setEntities(event.target.value === 'entities');
          }}
        >
          <option value="sections">Markdown sections</option>
          <option value="entities">Entities table</option>
        </select>
      </label>
      <label>
        Minimum files
        <input
          type="number"
          name="min_files"
          min={0}
          max={100}
          required
          defaultValue={current.min_files}
        />
      </label>
      <label>
        Maximum files
        <input
          type="number"
          name="max_files"
          min={0}
          max={100}
          required
          defaultValue={current.max_files}
        />
      </label>
      <label className="folders">
        <input type="checkbox" name="folder_allowed" defaultChecked={current.folder_allowed} />
        Allow directories
      </label>
    </Fields>
  );
}

type SectionProps = { starter: string; disabled: boolean; required?: string[] };

// Keep the controls in source order so FormData preserves it regardless of click order.
function Sections({ starter, disabled, required }: SectionProps) {
  const names = sectionNames(starter);
  return (
    <fieldset disabled={disabled}>
      <legend>Require these sections</legend>
      {names.length ? (
        names.map((name) => (
          <label key={name}>
            <input
              type="checkbox"
              name="section"
              value={name}
              defaultChecked={required?.includes(name)}
            />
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
