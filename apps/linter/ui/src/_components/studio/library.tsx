import * as S from "./styles";
import { Button, TextField } from "@mui/material";
import { useState } from "react";
import { type RunSummary, type Catalog, type Kind } from "./model";
export type View = Kind | "run";
export function records(catalog: Catalog, view: Kind) {
  switch (view) {
    case "skill":
      return catalog.skills;
    case "workflow":
      return catalog.workflows;
    case "task":
      return catalog.tasks;
  }
}
type Props = {
  catalog: Catalog;
  view: View;
  runs: RunSummary[];
  selected?: string | number;
  pick: (id?: string | number, group?: string) => void;
};
export function Library({ catalog, view, runs, selected, pick }: Props) {
  const [search, set] = useState("");
  const rows = matches(catalog, view, runs, search);
  const groups = Object.groupBy(rows, (row) => row.group);
  return (
    <>
      <TextField
        size="small"
        label={"Search " + view + "s"}
        value={search}
        onChange={(e) => {
          set(e.target.value);
        }}
      />
      {view !== "run" && (
        <Button
          variant="outlined"
          onClick={() => {
            pick();
          }}
        >
          + New {view}
        </Button>
      )}
      <S.List>
        {!rows.length && (
          <p>
            {search
              ? "No matches"
              : view === "run"
                ? "Start a run from a saved workflow."
                : "No " + view + "s yet"}
          </p>
        )}
        {Object.entries(groups).map(([group, items]) => (
          <div key={group}>
            {group && (
              <S.Group>
                <strong>{group}</strong> {items?.length}
                <button
                  title={"New " + view + " in " + group}
                  onClick={() => {
                    pick(undefined, group);
                  }}
                >
                  +
                </button>
              </S.Group>
            )}
            {items?.map(({ id, label, detail }) => (
              <S.Entry
                key={id}
                aria-current={id === selected}
                onClick={() => {
                  pick(id);
                }}
              >
                {label}
                <small>{detail}</small>
              </S.Entry>
            ))}
          </div>
        ))}
      </S.List>
    </>
  );
}
function matches(catalog: Catalog, view: View, runs: RunSummary[], search: string) {
  const rows = (view === "run" ? runs : records(catalog, view))
    .map((item) => {
      if ("status" in item)
        return {
          id: item.id,
          label: "#" + String(item.id) + " · " + item.name,
          group: "",
          detail: item.status === "complete" ? "Complete" : item.status,
        };
      const [group, label] = item.id.split("/");
      return {
        id: item.id,
        group: label ? (group ?? "") : "",
        label: label ?? item.id,
        detail: "steps" in item ? String(item.steps.length) + " stages" : "",
      };
    })
    .filter((row) =>
      (String(row.id) + " " + row.label).toLowerCase().includes(search.trim().toLowerCase()),
    );
  return rows;
}
