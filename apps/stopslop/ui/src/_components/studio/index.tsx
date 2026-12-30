import { Alert, Button, Snackbar } from '@mui/material';
import {
  type ComponentType,
  type Ref,
  useCallback,
  useEffect,
  useImperativeHandle,
  useState,
} from 'react';

import { deleteCatalogItem, saveCatalogItem } from '@/api/http';
import { libraryId } from '@/route';
import { loadError, useResource } from '@/store/app';

import { Loading, progress } from '../loading';
import { Editor } from './editor';
import { Library, type View } from './library';
import { type Catalog, type Document, type Kind, originOf, readCatalog, records } from './model';
import { Runs } from './runs';
import * as S from './styles';

export const chooseWorkflow = 'Choose a workflow';

type Props = {
  guard?: {
    canLeave: (dirty: boolean) => boolean;
    UnsavedChanges: ComponentType<{ dirty: boolean; saving: boolean }>;
  };
  onSelection?: (selection: Selection) => void;
  entry?: Selection;
  views: [View, ...View[]];
  switchView?: Ref<(view: View) => void>;
  onProjectChange?: () => void;
};

type Selection = { view: View; id?: string | number; group?: string };

export function Studio({ entry, views, guard, onSelection, switchView, onProjectChange }: Props) {
  const [selection, select] = useState<Selection>(entry ?? { view: views[0] });
  const [dirty, edit] = useState(false);
  const [saving, busy] = useState(false);
  const [revision, refresh] = useState(0);
  const [message, notify] = useState('');
  const { view, group } = selection;
  const { data: catalog, error } = useResource(readCatalog, revision, view !== 'run');
  const first =
    catalog && view !== 'run' && group === undefined ? records(catalog, view)[0]?.id : undefined;
  const id = selection.id ?? first;
  const selectRun = useCallback((id: number) => {
    select({ view: 'run', id });
  }, []);

  function navigate(next: Selection) {
    if (saving || (guard && !guard.canLeave(dirty))) return false;
    edit(false);
    select(next);
    return true;
  }

  useImperativeHandle(switchView, () => (next: View) => {
    if (next !== view && views.includes(next)) navigate({ view: next });
  });
  useEffect(() => {
    if (catalog || view === 'run') onSelection?.({ view, id });
  }, [onSelection, view, id, catalog]);
  if (view === 'run')
    return (
      <Runs
        id={typeof id === 'number' ? id : undefined}
        onProjectChange={onProjectChange ?? (() => undefined)}
        select={selectRun}
      />
    );
  if (!catalog)
    return (
      <CatalogStatus
        error={error}
        retry={() => {
          refresh(revision + 1);
        }}
      />
    );
  return (
    <S.Root data-catalog={view}>
      {guard && <guard.UnsavedChanges dirty={dirty} saving={saving} />}
      <CatalogPanel
        key={view}
        {...{ catalog, view, id, group, saving, edit, busy }}
        pick={(id, group = '') => navigate({ view, id, group })}
        start={(id) => {
          onProjectChange?.();
          selectRun(id);
        }}
        saved={(id, message) => {
          edit(false);
          select({ view, id });
          notify(message);
          refresh(revision + 1);
          if (view === 'workflow') onProjectChange?.();
        }}
      />
      <Snackbar
        open={!!message}
        message={message}
        autoHideDuration={2400}
        onClose={() => {
          notify('');
        }}
      />
    </S.Root>
  );
}

type PanelProps = Selection & {
  view: Kind;
  catalog: Catalog;
  saving: boolean;
  edit: (dirty: boolean) => void;
  busy: (saving: boolean) => void;
  pick: (id?: string | number, group?: string) => boolean;
  start: (id: number) => void;
  saved: (id: string | undefined, message: string) => void;
};

function CatalogPanel({
  catalog,
  view,
  id,
  group = '',
  saving,
  edit,
  busy,
  pick,
  start,
  saved,
}: PanelProps) {
  const item = records(catalog, view).find((record) => record.id === id);
  const [error, fail] = useState('');
  const [revision, bump] = useState(0);

  const write = definitionWriter({ view, catalog, busy, saved }, fail);
  return (
    <>
      {saving && (
        <S.Activity>
          <Loading label="Updating catalog…" inline />
        </S.Activity>
      )}
      <S.Side id={view === 'workflow' ? libraryId : undefined} inert={saving}>
        <Library
          {...{ catalog, view }}
          selected={id}
          pick={(next, group) => {
            if (!pick(next, group)) return;
            fail('');
            bump(revision + 1);
          }}
        />
      </S.Side>
      <S.Main inert={saving} aria-busy={saving}>
        {error && (
          <Alert
            severity="error"
            onClose={() => {
              fail('');
            }}
          >
            {error}
          </Alert>
        )}
        {id && !item ? (
          <Alert severity="warning">
            The {view} {id} is unavailable. Choose another {view}.
          </Alert>
        ) : (
          <Editor
            key={revision}
            kind={view}
            original={item}
            {...{ group, catalog, start }}
            dirty={edit}
            save={(value) => {
              void write(value);
            }}
            remove={() => {
              if (item) void write(item, true);
            }}
          />
        )}
      </S.Main>
    </>
  );
}

function CatalogStatus({ error, retry }: { error?: string; retry: () => void }) {
  if (!error) return <Loading label={progress.catalog} />;
  return (
    <Alert severity="error" action={<Button onClick={retry}>Retry</Button>}>
      {error}
    </Alert>
  );
}

function definitionWriter(
  { view, catalog, busy, saved }: Pick<PanelProps, 'view' | 'catalog' | 'busy' | 'saved'>,
  fail: (message: string) => void,
) {
  return async function write(value: Document, remove = false) {
    busy(true);
    fail('');
    try {
      if (remove) {
        const origin = originOf(catalog, view, value.id);
        if (origin !== 'override' && origin !== 'project') return;
        await deleteCatalogItem(view, value.id);
        if (origin === 'override') saved(value.id, 'Restored built-in ' + value.id);
        else saved(undefined, 'Deleted ' + value.id);
      } else {
        const result = await saveCatalogItem(view, value);
        saved(result.id, 'Saved ' + result.id);
      }
    } catch (reason) {
      fail(loadError(reason));
    } finally {
      busy(false);
    }
  };
}
