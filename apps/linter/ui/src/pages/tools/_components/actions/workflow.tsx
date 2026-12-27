import { EarlierNotes, useProgressNote } from "@/_components/studio/recovery";
import * as S from "./styles";
import { useState } from "react";
import Alert from "@mui/material/Alert";
import Button from "@mui/material/Button";
import TextField from "@mui/material/TextField";
import MenuItem from "@mui/material/MenuItem";
import { getRun, listRuns } from "@/api/http";
import { useRead } from "@/_components/studio/history";
import { Status } from "@/_components/status";
import {
  current,
  workflowsLink,
  runLink,
  proposalFor,
  readCatalog,
  type Catalog,
  type Run,
} from "@/_components/studio/model";
import type { Controls, Submit, StepProps, WorkflowProps } from "./model";

type WorkflowControls = WorkflowProps & Controls;
export function Workflow({ name, submit, revision, clear }: WorkflowControls) {
  const [attempt, retry] = useState(0);
  const start = name === "start";
  const catalog = useRead(readCatalog, start ? attempt : undefined);
  return (
    <>
      {start &&
        (catalog.data ? (
          <Start workflows={catalog.data.workflows} {...{ submit, clear }} />
        ) : (
          <Status error={catalog.error} />
        ))}
      {!start && <Picker {...{ name, submit, clear }} revision={revision + attempt} />}
      <S.Links>
        <Button href={workflowsLink}>Open workflows</Button>
        <Button
          onClick={() => {
            clear();
            retry((n) => n + 1);
          }}
        >
          Refresh
        </Button>
      </S.Links>
    </>
  );
}

function Picker({ name, submit, revision, clear }: WorkflowControls) {
  const list = useRead(listRuns, revision);
  const [selected, choose] = useState("");
  const runs = list.data ?? [];
  const run = runs.find((r) => String(r.id) === selected);
  const missing = selected !== "" && !run;
  if (!list.data) return <Status error={list.error} />;
  return (
    <>
      <TextField
        select
        label={name === "status" && !selected ? "Latest run" : "Run"}
        value={selected}
        onChange={(e) => {
          clear();
          choose(e.target.value);
        }}
      >
        <MenuItem value="">{name === "status" ? "Latest run" : "Choose a run"}</MenuItem>
        {missing && (
          <MenuItem disabled value={selected}>
            #{selected} · unavailable
          </MenuItem>
        )}
        {runs.map((r) => (
          <MenuItem key={r.id} value={String(r.id)}>
            #{r.id} · {r.name} · {r.status}
          </MenuItem>
        ))}
      </TextField>
      {missing ? (
        <Alert severity="warning">
          Run #{selected} is unavailable. Choose another run or refresh the list.
        </Alert>
      ) : (
        <RunAction {...{ name, submit }} id={run?.id} />
      )}
    </>
  );
}

function RunAction({ name, submit, id }: WorkflowProps & { id?: number }) {
  const detail = useRead(getRun, name === "status" ? undefined : id);
  if (name === "status")
    return (
      <Button
        variant="contained"
        onClick={() => {
          submit(id === undefined ? {} : { run: id });
        }}
      >
        View status
      </Button>
    );
  if (id === undefined) return null;
  if (!detail.data) return <Status error={detail.error} />;
  return (
    <>
      <EarlierNotes run={detail.data} />
      <Update key={id} run={detail.data} {...{ name, submit }} />
    </>
  );
}

function Start({
  workflows,
  submit,
  clear,
}: {
  workflows: Catalog["workflows"];
  submit: Submit;
  clear: () => void;
}) {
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
          clear();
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
  const { text, approved } = proposalFor(run, item);
  if (item.operation !== "apply")
    return <Alert severity="info">Select a setup run at change/specification.</Alert>;
  if (!approved)
    return <Alert severity="warning">The proposed specification needs human approval.</Alert>;
  return (
    <>
      <strong>Approved specification</strong>
      <S.Source>{text}</S.Source>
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
const labels: Record<Run["marks"][number], string> = {
  active: "Active",
  done: "Done",
  blocked: "Blocked",
  skipped: "Skipped",
};

function Mark({ run, item, submit }: StepProps) {
  const [status, set] = useState("");
  const [note, write] = useProgressNote(run, item);
  const approval = item.operation === "approval";
  return (
    <>
      <p>Done when · {item.task.done}</p>
      {approval && (
        <Alert severity="info">
          Only a person can approve this task.{" "}
          <Button href={runLink(run.id)}>Review run #{run.id}</Button>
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
        {run.marks.map((value) => (
          <MenuItem key={value} value={value}>
            {labels[value]}
          </MenuItem>
        ))}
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
