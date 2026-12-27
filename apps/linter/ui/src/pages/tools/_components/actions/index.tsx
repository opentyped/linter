import * as S from "./styles";
import { useState } from "react";
import Alert from "@mui/material/Alert";
import LinearProgress from "@mui/material/LinearProgress";
import { catalogSave, rawTool, type Tool } from "@/api/http";
import { catalogRead, workflowAction, type Submit } from "./model";
import { Definition, Inspect, Lookup, isInspection } from "./forms";
import { useRejectedMark } from "@/_components/studio/recovery";
import { Workflow } from "./workflow";
import { Output } from "./output";

function Fields({ name, submit, revision }: { name: string; submit: Submit; revision: number }) {
  if (isInspection(name)) return <Inspect {...{ name, submit }} />;
  if (name === catalogRead) return <Lookup submit={submit} />;
  if (name === catalogSave) return <Definition submit={submit} />;
  const action = workflowAction(name);
  if (action) return <Workflow name={action} {...{ submit, revision }} />;
  return <Alert severity="warning">Unsupported tool</Alert>;
}

export function Actions({ tool }: { tool: Tool }) {
  return <Runner key={tool.name} tool={tool} />;
}
function Runner({ tool }: { tool: Tool }) {
  const { notice, recover } = useRejectedMark();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [result, setResult] = useState<string>();
  const [revision, refresh] = useState(0);
  async function send(args: Record<string, unknown>) {
    setBusy(true);
    setError("");
    setResult(undefined);
    try {
      setResult(await rawTool(tool.name, args));
      refresh((n) => n + 1);
    } catch (reason) {
      if (workflowAction(tool.name) === "mark" && recover(reason, args)) refresh((n) => n + 1);
      else setError(String(reason));
    } finally {
      setBusy(false);
    }
  }
  const submit: Submit = (args) => {
    void send(args);
  };
  return (
    <S.Layout>
      <S.Runner inert={busy}>
        <h3>{tool.name}</h3>
        <p>{tool.description}</p>
        <Fields name={tool.name} {...{ submit, revision }} />
      </S.Runner>
      <S.Runner aria-live="polite">
        <h3>Result</h3>
        {busy && <LinearProgress />}
        {notice}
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
