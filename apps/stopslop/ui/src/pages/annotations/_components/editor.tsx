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
  scopeOf,
  type Session,
  textError,
} from '../model';
import { Context, type usePreview } from './context';
import { Fields } from './fields';

type PreviewProps = { source: ReturnType<typeof usePreview>; refresh: () => void };

type ViewProps = PreviewProps & {
  item: Annotation;
  mode: Mode;
  onEdit: (item: Annotation) => void;
  remove: (item: Annotation) => void;
};

function reviewMessage(draft: Draft, base?: Annotation) {
  const scope = scopeOf(draft.scope);
  if (base && (base.path !== draft.path || scopeOf(base.scope) !== scope))
    return 'Check this note against the new target before confirming.';
  if (scope === 'lines')
    return 'The file changed or is missing. Check this note and its range against the current source.';
  // Unavailable targets have a single recovery message beside their path.
  if (base && !base.source_revision?.trim()) return;
  return `The ${scope} changed. Check this note against the current ${scope} before confirming.`;
}

function Review({ draft, base }: Pick<Session, 'draft' | 'base'>) {
  const message = reviewMessage(draft, base);
  if (!message) return null;
  return (
    <Alert severity="warning">
      <strong>Needs review.</strong> {message}
    </Alert>
  );
}

export function RunLink({ id }: { id?: number | null }) {
  return id ? <a href={runLink(id)}>Workflow run #{id}</a> : null;
}

export function View({ item, mode, onEdit, remove, source, refresh }: ViewProps) {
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
        {item.stale && <Review draft={item} base={item} />}
        <p>{item.note}</p>
        <Context {...{ source, refresh }} />
      </main>
    </>
  );
}

type Props = PreviewProps & {
  version: number;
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
      <strong>
        The annotation or its target changed. Compare the latest version with your draft.
      </strong>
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

function status({ session, incoming, modified, source }: Props) {
  const { base, draft } = session;
  const conflict = incoming && base?.revision !== incoming.revision ? incoming : undefined;
  const review = needsReview(session, incoming, source.revision);
  const issue = textError(draft);
  const ready = !base || (incoming && (review || modified));
  return { conflict, review, issue, disabled: !ready || !!conflict || !source.ready || !!issue };
}

export function Editor(props: Props) {
  const { session, change, open, submit, modified } = props;
  const { source, refresh } = props;
  const { draft, base } = session;
  const { conflict, review, issue, disabled } = status(props);

  function update(patch: Partial<Draft>) {
    change({ ...session, draft: { ...draft, ...patch } });
  }

  function pick(line: number, extend: boolean) {
    const first = extend ? (draft.start_line ?? line) : line;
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
        {review && !conflict && <Review draft={draft} base={base} />}
        <Fields {...props} {...{ draft, update }} pathIssue={source.pathIssue} />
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
            if (source.revision) submit(source.revision);
          }}
        >
          {review ? 'Confirm review' : 'Save annotation'}
        </Button>
      </LibraryFooter>
    </>
  );
}
