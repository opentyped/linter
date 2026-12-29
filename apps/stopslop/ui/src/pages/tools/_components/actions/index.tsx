import Alert from '@mui/material/Alert';
import { useState } from 'react';

import { Loading, type LoadingLabel, progress, runLabels } from '@/_components/loading';
import { annotationsSearch, docsSearch } from '@/_components/search';
import { catalogSearch } from '@/_components/studio/model';
import { Drafts, useProgress } from '@/_components/studio/recovery';
import { catalogSave, rawTool, type Tool } from '@/api/http';
import { checkTool } from '@/api/tools';
import { draftGuard } from '@/route';

import { CatalogSearch, Definition, Lookup } from './catalog';
import { DocsAppend, docsAppend } from './docs';
import { Inspect, isInspection, LibrarySearch } from './forms';
import { catalogRead, type Controls, type Submit, workflowAction } from './model';
import { Output } from './output';
import * as S from './styles';
import { Workflow } from './workflow';

function Fields({ name, busy, ...controls }: Controls & { name: string; busy: boolean }) {
  const { submit } = controls;
  if (isInspection(name)) return <Inspect {...{ name, submit }} />;
  if (name === catalogRead) return <Lookup {...controls} />;
  if (name === catalogSearch) return <CatalogSearch {...controls} />;
  if (name === docsSearch || name === annotationsSearch)
    return <LibrarySearch name={name} {...controls} />;
  if (name === catalogSave) return <Definition {...controls} saving={busy} />;
  if (name === docsAppend) return <DocsAppend {...controls} busy={busy} />;
  const action = workflowAction(name);
  if (action) return <Workflow name={action} {...controls} />;
  return <Alert severity="warning">Unsupported tool</Alert>;
}

function operation(name: string): LoadingLabel {
  if (name === checkTool) return 'Checking project…';
  if (name === catalogSave) return 'Saving definition…';
  if (name === catalogRead) return progress.catalog;
  if (name === catalogSearch) return progress.catalogSearch;
  if (name === docsSearch) return progress.documentSearch;
  if (name === annotationsSearch) return progress.annotationSearch;
  if (name === docsAppend) return 'Appending Markdown…';
  const action = workflowAction(name);
  return action ? runLabels[action] : 'Running tool…';
}

export function Actions({ tool, onProjectChange }: { tool: Tool; onProjectChange: () => void }) {
  const { notice, recover, drafts, unsaved } = useProgress();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [result, setResult] = useState<string>();
  const [revision, refresh] = useState(0);

  function clear() {
    setError('');
    setResult(undefined);
  }

  async function send(args: Record<string, unknown>, onSuccess?: () => void) {
    setBusy(true);
    clear();
    try {
      setResult(await rawTool(tool.name, args));
      onSuccess?.();
      const action = workflowAction(tool.name);
      if (action === 'mark') drafts.submitted(args);
      if (action === 'apply' || action === 'start' || tool.name === catalogSave) onProjectChange();
      if (action !== 'status') refresh((n) => n + 1);
    } catch (reason) {
      if (workflowAction(tool.name) === 'mark' && recover(reason, args)) refresh((n) => n + 1);
      else setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  const submit: Submit = (args, onSuccess) => {
    void send(args, onSuccess);
  };
  return (
    <S.Layout>
      {tool.name !== catalogSave && tool.name !== docsAppend && (
        <draftGuard.UnsavedChanges dirty={unsaved} saving={busy && unsaved} />
      )}
      <S.Runner inert={busy}>
        <h3>{tool.name}</h3>
        <p>{tool.description}</p>
        <Drafts.Provider value={drafts}>
          <Fields name={tool.name} {...{ submit, revision, clear, busy }} />
        </Drafts.Provider>
      </S.Runner>
      <S.Runner>
        <h3>Result</h3>
        {busy && <Loading label={operation(tool.name)} inline />}
        {!busy && notice}
        {error && <Alert severity="error">{error}</Alert>}
        {result !== undefined ? (
          <Output key={revision} result={result} name={tool.name} submit={submit} />
        ) : (
          !busy && !error && !notice && <p>Run the tool to see its output.</p>
        )}
      </S.Runner>
    </S.Layout>
  );
}
