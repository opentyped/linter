import * as S from "./styles";
import { useEffect, useState } from "react";
import Alert from "@mui/material/Alert";
import Button from "@mui/material/Button";
import TextField from "@mui/material/TextField";
import MenuItem from "@mui/material/MenuItem";
import { Status, type Resource } from "@/_components/status";
import { current, type Catalog, type Run } from "@/_components/studio/model";
import { request } from "@/api/http";
import { workflowsLink, type Submit, type StepProps, type WorkflowProps } from "./model";

export function Workflow({ name, submit, revision }: WorkflowProps & { revision: number }) {
  const { state, refresh } = useCatalog(revision);
  const [selected, choose] = useState("");
  const catalog = state.data;
  const runs = recent(catalog);
  const run = runs.find((r) => String(r.id) === selected);
  return (
    <>
      {catalog && name === "start" && <Start workflows={catalog.workflows} submit={submit} />}
      {catalog && name !== "start" && (
        <>
          <TextField
            select
            label={name === "status" && !run ? "Latest run" : "Run"}
            value={run ? selected : ""}
            onChange={(e) => {
              choose(e.target.value);
            }}
          >
            <MenuItem value="">{name === "status" ? "Latest run" : "Choose a run"}</MenuItem>
            {runs.map((r) => (
              <MenuItem key={r.id} value={String(r.id)}>
                #{r.id} · {r.name} · {current(r)?.status ?? "complete"}
              </MenuItem>
            ))}
          </TextField>
          {name === "status" ? (
            <Button
              variant="contained"
              onClick={() => {
                submit(run ? { run: run.id } : {});
              }}
            >
              View status
            </Button>
          ) : (
            run && <Update key={run.id} {...{ run, name, submit }} />
          )}
        </>
      )}
      {!catalog && <Status error={state.error} />}
      <S.Links>
        <Button href={workflowsLink}>Open workflows</Button>
        <Button onClick={refresh}>Refresh</Button>
      </S.Links>
    </>
  );
}

function Start({ workflows, submit }: { workflows: Catalog["workflows"]; submit: Submit }) {
  const [name, select] = useState("");
  const [mode, change] = useState("full");
  const [text, set] = useState("");
  return (
    <>
      <TextField
        label="Workflow"
        select
        value={name}
        helperText={workflows.find((w) => w.id === name)?.description}
        onChange={(e) => {
          select(e.target.value);
          change("full");
        }}
      >
        {workflows.map((w) => (
          <MenuItem key={w.id} value={w.id}>
            {w.id}
          </MenuItem>
        ))}
      </TextField>
      <TextField
        label="Mode"
        select
        value={mode}
        onChange={(e) => {
          change(e.target.value);
        }}
      >
        <MenuItem value="full">Full</MenuItem>
        <MenuItem value="plan">Plan · read only</MenuItem>
        {name === "refactor" && <MenuItem value="review">Review · assessment only</MenuItem>}
      </TextField>
      <TextField
        label="Request and constraints"
        multiline
        minRows={3}
        value={text}
        onChange={(e) => {
          set(e.target.value);
        }}
      />
      <Button
        variant="contained"
        disabled={!name || !text.trim()}
        onClick={() => {
          submit({ name, request: text, mode });
        }}
      >
        Start run
      </Button>
    </>
  );
}

function Update({ run, name, submit }: WorkflowProps & { run: Run }) {
  const item = current(run);
  if (!item) return <Alert severity="info">Run complete</Alert>;
  return (
    <>
      <p>{run.request}</p>
      <strong>
        {item.position} · {item.stage} / {item.task.id}
      </strong>
      <p>{item.task.goal}</p>
      {name === "apply" ? (
        <Apply {...{ run, item, submit }} />
      ) : (
        <Mark key={String(item.position) + item.status} {...{ run, item, submit }} />
      )}
    </>
  );
}

function Apply({ run, item, submit }: StepProps) {
  const done = run.items.filter((i) => i.position < item.position && i.status === "done");
  const proposal = done.findLast((i) => i.operation === "proposal");
  const approved =
    proposal &&
    done.some((i) => i.position > proposal.position && i.operation === "approval" && i.note.trim());
  if (item.operation !== "apply")
    return <Alert severity="info">Select a setup run at change/specification.</Alert>;
  if (!approved)
    return <Alert severity="warning">The proposed specification needs human approval.</Alert>;
  return (
    <>
      <strong>Approved specification</strong>
      <S.Source>{proposal.note}</S.Source>
      <Button
        variant="contained"
        onClick={() => {
          submit({ run: run.id });
        }}
      >
        Apply specification and lock
      </Button>
    </>
  );
}
function Mark({ run, item, submit }: StepProps) {
  const [status, set] = useState("");
  const [note, write] = useState("");
  const approval = item.operation === "approval";
  return (
    <>
      <p>Done when · {item.task.done}</p>
      {approval && (
        <Alert severity="info">
          Only a person can approve the proposal. Open Workflows and select Runs to review it.
        </Alert>
      )}
      <TextField
        select
        label="Status"
        value={status}
        onChange={(e) => {
          set(e.target.value);
        }}
      >
        {item.status !== "active" && <MenuItem value="active">Active</MenuItem>}
        {!approval && <MenuItem value="done">Done</MenuItem>}
        <MenuItem value="blocked">Blocked</MenuItem>
        {!item.operation && <MenuItem value="skipped">Skipped</MenuItem>}
      </TextField>
      <TextField
        multiline
        minRows={3}
        label={
          item.operation === "proposal" && status === "done"
            ? "Exact proposed arch.spec"
            : "Evidence or reason"
        }
        required={status !== "active"}
        value={note}
        onChange={(e) => {
          write(e.target.value);
        }}
      />
      <Button
        variant="contained"
        disabled={!status || (status !== "active" && !note.trim())}
        onClick={() => {
          submit({ run: run.id, position: item.position, status, note });
        }}
      >
        Mark progress
      </Button>
    </>
  );
}
function useCatalog(revision: number) {
  const [attempt, retry] = useState(0);
  const [state, set] = useState<Resource<Catalog>>({});

  useEffect(() => {
    let live = true;
    void request<Catalog>("/api/catalog").then(
      (data) => {
        if (live) set({ data });
      },
      (err: unknown) => {
        if (live) set({ error: String(err) });
      },
    );
    return () => {
      live = false;
    };
  }, [revision, attempt]);
  return {
    state,
    refresh: () => {
      set({});
      retry((n) => n + 1);
    },
  };
}

function recent(catalog?: Catalog) {
  return catalog?.runs.toSorted((a, b) => b.id - a.id) ?? [];
}
