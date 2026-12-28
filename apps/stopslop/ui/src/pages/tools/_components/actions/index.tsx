import Alert from '@mui/material/Alert';
import { useState } from 'react';

import { Loading, type LoadingLabel, progress, runLabels } from '@/_components/loading';
import { Drafts, useProgress } from '@/_components/studio/recovery';
import { catalogSave, rawTool, type Tool } from '@/api/http';
import { draftGuard } from '@/route';

import { Definition, Inspect, isInspection, Lookup } from './forms';
import { catalogRead, type Controls, type Submit, workflowAction } from './model';
import { Output } from './output';
import * as S from './styles';
import { Workflow } from './workflow';

function Fields({ name, busy, ...controls }: Controls & { name: string; busy: boolean }) {
  const { submit } = controls;
  if (isInspection(name)) return <Inspect {...{ name, submit }} />;
  if (name === catalogRead) return <Lookup submit={submit} />;
  if (name === catalogSave) return <Definition submit={submit} saving={busy} />;
  const action = workflowAction(name);
  if (action) return <Workflow name={action} {...controls} />;
  return <Alert severity="warning">Unsupported tool</Alert>;
}

function operation(name: string): LoadingLabel {
  if (name === 'arch_check') return 'Checking project…';
  if (name === catalogSave) return 'Saving definition…';
  if (name === catalogRead) return progress.catalog;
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
      {tool.name !== catalogSave && (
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
