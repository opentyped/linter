import { useReplace } from "@/route";
import Alert from "@mui/material/Alert";
import Button from "@mui/material/Button";
import { Studio, chooseWorkflow } from "@/_components/studio";
import { workflowsLink, runLink, validId } from "@/_components/studio/model";

function entry(target: string) {
  const run = /^run:([1-9]\d*)$/.exec(target);
  if (run && Number.isSafeInteger(Number(run[1])))
    return { view: "run" as const, id: Number(run[1]) };
  if (validId(target, "workflow")) return { view: "workflow" as const, id: target };
}

function selectionPath({ view, id }: { view: string; id?: string | number }) {
  const hash =
    view === "run" && typeof id === "number"
      ? runLink(id)
      : view === "workflow" && id
        ? `${workflowsLink}/${id}`
        : workflowsLink;
  return hash.slice(1);
}

export default function Workflows({
  target,
  onProjectChange,
}: {
  target: string;
  onProjectChange: () => void;
}) {
  const replace = useReplace();
  const selection = entry(target);
  if (target && !selection)
    return (
      <Alert severity="warning" action={<Button href={workflowsLink}>{chooseWorkflow}</Button>}>
        Invalid workflow link. Check the workflow name or use a positive run number.
      </Alert>
    );
  return (
    <Studio
      entry={selection}
      onSelection={(next) => {
        replace(selectionPath(next));
      }}
      onProjectChange={onProjectChange}
      views={["workflow", "task", "run"]}
    />
  );
}
