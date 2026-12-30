import Alert from '@mui/material/Alert';
import { useState } from 'react';

import { Loading, type LoadingLabel, progress } from '@/_components/loading';
import { annotationsSearch, docsSearch } from '@/_components/search';
import { catalogSearch } from '@/_components/studio/model';
import { catalogSave, rawTool, type Tool } from '@/api/http';
import { checkTool, toolLabel, workflowTools as workflow } from '@/api/tools';

import { AssignedFields } from './assigned';
import { CatalogSearch, Definition, Lookup } from './catalog';
import { DocsAppend, docsAppend } from './docs';
import { Inspect, isInspection, LibrarySearch } from './forms';
import { accepts, catalogRead, type Controls, isWorkflow, type Submit } from './model';
import { Output } from './output';
import * as S from './styles';
import { Workflow } from './workflow';

const updates = new Set<string>([
  workflow.start,
  workflow.claim,
  workflow.submit,
  workflow.consolidate,
  docsAppend,
]);

type Props = { tool: Tool; onProjectChange: () => void; assignment?: string };

function Fields({
  tool,
  assignment,
  busy,
  ...controls
}: Controls & Omit<Props, 'onProjectChange'> & { busy: boolean }) {
  const name = tool.name;
  const { submit } = controls;
  if (accepts(tool, 'directory')) return <AssignedFields {...{ tool, assignment, submit, busy }} />;
  if (isInspection(name)) return <Inspect {...{ name, submit, assignment }} />;
  if (name === catalogSearch) return <CatalogSearch {...controls} />;
  if (name === docsSearch || name === annotationsSearch)
    return <LibrarySearch name={name} {...controls} />;
  if (assignment) return <AssignedFields {...{ tool, submit, busy }} />;
  if (name === catalogRead) return <Lookup {...controls} />;
  if (name === catalogSave) return <Definition {...controls} saving={busy} />;
  if (name === docsAppend) return <DocsAppend {...controls} busy={busy} />;
  if (isWorkflow(name)) return <Workflow name={name} busy={busy} {...controls} />;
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
  return 'Running tool…';
}

export function Actions({ tool, onProjectChange, assignment }: Props) {
  const name = tool.name;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [result, setResult] = useState<{ text: string; args: Record<string, unknown> }>();
  const [revision, refresh] = useState(0);

  function clear() {
    setError('');
    setResult(undefined);
  }

  async function send(args: Record<string, unknown>, onSuccess?: () => void) {
    setBusy(true);
    clear();
    try {
      setResult({ text: await rawTool(name, args), args });
      onSuccess?.();
      if (!assignment && (name === catalogSave || name === workflow.start)) onProjectChange();
      if (updates.has(name)) refresh((n) => n + 1);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  const submit: Submit = (args, onSuccess) => {
    void send(assignment ? { ...args, assignment } : args, onSuccess);
  };
  return (
    <S.Layout>
      <S.Runner inert={busy}>
        <h3>{toolLabel(name)}</h3>
        <p>{tool.description}</p>
        <Fields {...{ tool, assignment, submit, revision, clear, busy }} />
      </S.Runner>
      <S.Runner>
        <h3>Result</h3>
        {busy && <Loading label={operation(tool.name)} inline />}
        {error && <Alert severity="error">{error}</Alert>}
        {result !== undefined ? (
          <Output
            key={revision}
            result={result.text}
            args={result.args}
            name={name}
            submit={submit}
          />
        ) : (
          !busy && !error && <p>Run the tool to see its output.</p>
        )}
      </S.Runner>
    </S.Layout>
  );
}
