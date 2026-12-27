import styled from "@emotion/styled";
import Alert from "@mui/material/Alert";
import { useState } from "react";
import { ApiError } from "@/api/http";

const Note = styled.pre`
  max-height: 8rem;
  overflow: auto;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
`;

function changed(error: ApiError) {
  if (error.kind === "aborted") {
    return error.reason === "stale_position" || error.reason === "already_active";
  }
  return error.kind === "failed_precondition" && error.reason === "run_complete";
}

export function rejectedMark(error: ApiError, mark: Record<string, unknown>) {
  const { run, position, note } = mark;
  if (
    typeof run !== "number" ||
    typeof position !== "number" ||
    error.details.metadata?.run !== String(run) ||
    !changed(error)
  )
    return;
  return { run, position, note: typeof note === "string" ? note : "", message: error.message };
}

// A rejected note stays associated with the old position, never the refreshed form.
export function useRejectedMark() {
  const [rejected, set] = useState<ReturnType<typeof rejectedMark>>();
  function recover(error: unknown, mark: Record<string, unknown>) {
    if (!(error instanceof ApiError)) return false;
    const refusal = rejectedMark(error, mark);
    if (!refusal) return false;
    set(refusal);
    return true;
  }
  const notice = rejected && (
    <Alert
      severity="warning"
      onClose={() => {
        set(undefined);
      }}
    >
      Run #{rejected.run}, step {rejected.position} was not updated. {rejected.message}
      {rejected.note && (
        <details>
          <summary>Unsaved note</summary>
          <Note>{rejected.note}</Note>
        </details>
      )}
    </Alert>
  );
  return { notice, recover };
}
