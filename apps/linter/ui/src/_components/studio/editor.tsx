import * as S from "./styles";
import { Button } from "@mui/material";
import { useState } from "react";
import { Fields } from "./fields";
import { Graph } from "./graph";
import { Start } from "./runs";
import { blank, part, validId, type Catalog, type Kind, type Document } from "./model";

type Props = {
  catalog: Catalog;
  kind: Kind;
  original?: Document;
  group: string;
  save: (value: Document) => void;
  remove: (id: string) => void;
  start: (request: string, mode: string) => void;
  dirty: (changed: boolean) => void;
};
function problem(value: Document, kind: Kind, catalog: Catalog, existing: boolean) {
  if (!validId(value.id, kind)) return "Enter a valid name";
  if (
    !existing &&
    catalog[kind === "skill" ? "skills" : kind === "task" ? "tasks" : "workflows"].some(
      (d) => d.id === value.id,
    )
  )
    return "Name already in use";
  if ("steps" in value) {
    const names = value.steps.map((s) => s.name);
    if (!names.length || value.steps.some((s) => !s.tasks.length))
      return "Add at least one task per stage";
    if (!names.every((name) => part.test(name)))
      return "Use lowercase stage names with digits, - or _";
    if (new Set(names).size !== names.length) return "Use unique stage names";
  }
  return "";
}

export function Editor({ catalog, kind, original, group, save, remove, start, dirty }: Props) {
  const base = original ?? blank(kind, group);
  const [value, set] = useState(base);
  const changed = JSON.stringify(value) !== JSON.stringify(base);
  const change = (next: Document) => {
    set(next);
    dirty(JSON.stringify(next) !== JSON.stringify(base));
  };
  const issue = problem(value, kind, catalog, !!original);
  const workflow = "steps" in value;
  const Container = workflow ? "div" : S.Scroll;
  return (
    <S.Editor>
      <S.Bar>
        <h2>{original?.id ?? "New " + kind}</h2>
        <S.Actions>
          {original && (
            <Button
              color="error"
              onClick={() => {
                if (confirm("Delete " + original.id + "?")) remove(original.id);
              }}
            >
              Delete
            </Button>
          )}
          {changed && (
            <Button
              onClick={() => {
                change(base);
              }}
            >
              Reset
            </Button>
          )}
          <Button
            variant="contained"
            disabled={!changed || !!issue}
            onClick={() => {
              save(value);
            }}
          >
            Save {kind}
          </Button>
        </S.Actions>
      </S.Bar>
      {issue && <S.Hint>{issue}</S.Hint>}
      <Container>
        <Fields
          {...{ kind, value, change }}
          existing={!!original}
          skills={catalog.skills.map((s) => s.id)}
        />
      </Container>
      {workflow && (
        <>
          <Graph
            steps={value.steps}
            tasks={catalog.tasks}
            change={(steps) => {
              change({ ...value, steps });
            }}
          />
          {original && !changed ? (
            <Start name={value.id} start={start} />
          ) : (
            <S.Hint>Save the workflow to start a run.</S.Hint>
          )}
        </>
      )}
    </S.Editor>
  );
}
