import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';

import { LibraryFooter, LibraryHeader, reviewLabel } from '@/_components/library';
import { draftActions } from '@/_components/status';
import { annotationsLink, runLink } from '@/api/routes';

import {
  type Annotation,
  type Draft,
  edit,
  locationOf,
  type Mode,
  type Session,
  textError,
} from '../model';
import { Context, usePreview } from './context';
import { Fields } from './fields';

type RefreshProps = { version: number; refresh: () => void };

type ViewProps = RefreshProps & {
  item: Annotation;
  mode: Mode;
  onEdit: (item: Annotation) => void;
  remove: (item: Annotation) => void;
};

function Review() {
  return (
    <Alert severity="warning">
      <strong>Needs review.</strong> The file changed or is missing. Check this note and its range
      against the current source.
    </Alert>
  );
}

export function RunLink({ id }: { id?: number | null }) {
  return id ? <a href={runLink(id)}>Workflow run #{id}</a> : null;
}

export function View({ item, mode, onEdit, remove, version, refresh }: ViewProps) {
  const source = usePreview(item, version);
  return (
    <>
      <LibraryHeader>
        <strong>
          {item.group} · #{item.id}
        </strong>
        <RunLink id={item.workflow_id} />
        {mode !== 'workspace' && <a href={`${annotationsLink()}/${item.id}`}>Open annotation</a>}
        {(mode === 'workspace' || mode === 'delete') && (
          <Button
            color="error"
            onClick={() => {
              remove(item);
            }}
          >
            Delete
          </Button>
        )}
        {(mode === 'workspace' || mode === 'save') && (
          <Button
            variant="outlined"
            onClick={() => {
              onEdit(item);
            }}
          >
            {item.stale ? 'Review' : 'Edit'}
          </Button>
        )}
      </LibraryHeader>
      <main>
        {item.stale && <Review />}
        <p>{item.note}</p>
        <Context {...{ source, refresh }} />
      </main>
    </>
  );
}

type Props = RefreshProps & {
  session: Session;
  incoming?: Annotation;
  change: (session: Session) => void;
  open: (id?: number) => void;
  submit: (revision: string) => void;
  groups: Annotation[];
  modified: boolean;
};

function Conflict({ item, keep }: { item: Annotation; keep: () => void }) {
  return (
    <Alert severity="warning">
      <strong>This annotation changed. Compare the latest version with your draft.</strong>
      <p>
        {item.group} · {locationOf(item)} · {item.stale ? reviewLabel : 'Saved'}
      </p>
      <RunLink id={item.workflow_id} />
      <p>{item.note}</p>
      <Button onClick={keep}>{draftActions.keep}</Button>
    </Alert>
  );
}

function needsReview(session: Session, incoming?: Annotation, revision?: string) {
  if (session.base?.stale || incoming?.stale) return true;
  return !!session.linkedRevision && !!revision && session.linkedRevision !== revision;
}

function status({ session, incoming, modified }: Props, revision?: string) {
  const { base, draft } = session;
  const conflict = incoming && base?.revision !== incoming.revision ? incoming : undefined;
  const review = needsReview(session, incoming, revision);
  const issue = textError(draft);
  const ready = !base || (incoming && (review || modified));
  return { conflict, review, issue, disabled: !ready || !!conflict || !revision || !!issue };
}

export function Editor(props: Props) {
  const { session, change, open, submit, modified } = props;
  const { version, refresh } = props;
  const { draft, base } = session;
  const source = usePreview(draft, version);
  const revision = source.data?.first.revision;
  const { conflict, review, issue, disabled } = status(props, revision);

  function update(patch: Partial<Draft>) {
    change({ ...session, draft: { ...draft, ...patch } });
  }

  function pick(line: number, extend: boolean) {
    const first = extend ? draft.start_line : line;
    update({ start_line: Math.min(first, line), end_line: Math.max(first, line) });
  }

  return (
    <>
      <LibraryHeader>
        <strong>{base ? `Annotation #${base.id}` : 'New annotation'}</strong>
        {modified && <small>Unsaved</small>}
        <RunLink id={draft.workflow_id} />
      </LibraryHeader>
      <main>
        {conflict && (
          <Conflict
            item={conflict}
            keep={() => {
              change({ ...edit(conflict), draft });
            }}
          />
        )}
        {review && <Review />}
        <Fields {...props} {...{ draft, update }} />
        <Context {...{ source, refresh, pick }} />
      </main>
      <LibraryFooter>
        <small>{issue ?? `${Array.from(draft.note.trim()).length} / 4,000`}</small>
        <Button
          onClick={() => {
            open(base?.id);
          }}
        >
          {conflict ? draftActions.discard : 'Cancel'}
        </Button>
        <Button
          variant="contained"
          disabled={disabled}
          onClick={() => {
            if (revision) submit(revision);
          }}
        >
          {review ? 'Confirm review' : 'Save annotation'}
        </Button>
      </LibraryFooter>
    </>
  );
}
