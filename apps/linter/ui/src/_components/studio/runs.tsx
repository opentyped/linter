import styled from "@emotion/styled";
import * as S from "./styles";
import { MarkdownPreview } from "@/_components/markdown";
import { Button, MenuItem, LinearProgress, TextField } from "@mui/material";
import { useState } from "react";
import { current, type Item, type Mark, type Progress, type Run } from "./model";

const Mode = styled(TextField)`
  min-width: 104px;
`;

type StartProps = { name: string; start: (request: string, mode: string) => void };
export function Start({ start, name }: StartProps) {
  const [mode, setMode] = useState("full");
  const [request, set] = useState("");
  return (
    <S.Bar>
      <TextField
        fullWidth
        label="Run request"
        value={request}
        onChange={(e) => {
          set(e.target.value);
        }}
        multiline
        maxRows={3}
      />
      <Mode
        select
        label="Mode"

        value={mode}
        onChange={(e) => {
          setMode(e.target.value);
        }}
      >
        <MenuItem value="full">Full</MenuItem>
        <MenuItem value="plan">Plan</MenuItem>
        {name === "refactor" && <MenuItem value="review">Review</MenuItem>}
      </Mode>
      <Button
        variant="contained"
        disabled={!request.trim()}
        onClick={() => {
          start(request, mode);
        }}
      >
        Start run
      </Button>
    </S.Bar>
  );
}

type MarkProps = {
  required: boolean;
  run: number;
  proposal?: string;
  item: Item;
  mark: (progress: Progress) => void;
};
function Actions({ required, run, proposal, item, mark }: MarkProps) {
  const [note, set] = useState("");
  const approve = item.operation === "approval";
  const send = (status: Mark) => {
    mark({ run, position: item.position, status, note });
  };
  const empty = !note.trim();
  return (
    <S.ItemFields>
      {item.operation === "goal" && (
        <Button href="#/docs/goal" target="_blank">
          Edit project goal
        </Button>
      )}
      {approve && (
        <>
          <strong>Proposed architecture</strong>
          <pre>{proposal ?? "No completed specification is available."}</pre>
          <p>Human approval applies only to the exact specification shown above.</p>
        </>
      )}
      <TextField
        label={
          item.operation === "proposal"
            ? "Progress note · exact proposed specification"
            : "Progress note"
        }
        multiline
        minRows={2}
        value={note}
        onChange={(e) => {
          set(e.target.value);
        }}
        helperText={
          approve ? "Required to approve or block." : "Required to finish, skip or block a task."
        }
      />
      <S.Actions>
        <Button
          variant="contained"
          disabled={empty || (approve && !proposal?.trim())}
          onClick={() => {
            send("done");
          }}
        >
          {approve ? "Approve architecture" : "Done"}
        </Button>
        {item.status !== "active" && (
          <Button
            onClick={() => {
              send("active");
            }}
          >
            Mark active
          </Button>
        )}
        <Button
          disabled={empty}
          onClick={() => {
            send("blocked");
          }}
        >
          Block
        </Button>
        {!required && (
          <Button
            disabled={empty}
            onClick={() => {
              send("skipped");
            }}
          >
            Skip
          </Button>
        )}
      </S.Actions>
    </S.ItemFields>
  );
}
function Snapshot({ item }: { item: Item }) {
  const { task, note, lessons } = item;
  return (
    <S.Snapshot>
      <strong>{task.description}</strong>
      <p>
        <b>When</b> {task.when}
      </p>
      <p>
        <b>Goal</b> {task.goal}
      </p>
      <p>
        <b>Done when</b> {task.done}
      </p>
      {task.delegate && <p>Delegated task</p>}
      {task.skills.map((id) => {
        const lesson = lessons?.find((s) => s.id === id);
        return lesson ? (
          <details key={id}>
            <summary>{id}</summary>
            <MarkdownPreview value={lesson.body} />
          </details>
        ) : (
          <p key={id}>{id}</p>
        );
      })}
      {note && (
        <p>
          <b>Note</b> {note}
        </p>
      )}
    </S.Snapshot>
  );
}

type Execution = { run: Run; apply: () => void; mark: MarkProps["mark"] };
function Controls({ run, item, apply, mark }: Execution & { item: Item }) {
  const prior = run.items.filter((i) => i.position < item.position && i.status === "done");
  const spec = prior.findLast((i) => i.operation === "proposal");
  const approved =
    spec?.note.trim() &&
    prior.some((i) => i.operation === "approval" && i.position > spec.position && i.note.trim());
  const required = Boolean(item.operation);
  return (
    <>
      {item.operation === "apply" && (
        <S.ItemFields>
          <strong>Apply the approved specification to arch/arch.spec and update the lock.</strong>
          <pre>{spec?.note}</pre>
          {approved ? (
            <Button variant="outlined" onClick={apply}>
              Apply approved specification
            </Button>
          ) : (
            <p>Human approval of this proposal is required.</p>
          )}
          <p>Verify the lock and coverage before marking done.</p>
        </S.ItemFields>
      )}
      <Actions
        required={required}
        proposal={spec?.note}
        key={item.status + item.note}
        run={run.id}
        item={item}
        mark={mark}
      />
    </>
  );
}
export function Status({
  run,
  mark,
  apply,
}: {
  run: Run;
  apply: () => void;
  mark: MarkProps["mark"];
}) {
  const next = current(run);
  const total = run.items.length;
  const finished = next ? next.position - 1 : total;
  return (
    <S.Scroll>
      <S.Sheet>
        <S.SheetBar>
          <h2>
            #{run.id} · {run.name}
          </h2>
          <strong>
            {finished}/{total} · {next?.status ?? "Complete"}
          </strong>
        </S.SheetBar>
        <LinearProgress variant="determinate" value={total ? (100 * finished) / total : 100} />
        <S.Request>{run.request}</S.Request>
        {run.items.map((item) => (
          <S.Item key={item.position} open={item === next} data-current={item === next}>
            <summary>
              {item.position}. {item.stage} / {item.task.id}
              <strong>{item.status}</strong>
            </summary>
            <Snapshot item={item} />
            {item === next && <Controls {...{ run, item, apply, mark }} />}
          </S.Item>
        ))}
      </S.Sheet>
    </S.Scroll>
  );
}
