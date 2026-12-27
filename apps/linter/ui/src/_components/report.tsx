import styled from "@emotion/styled";
import type { Problem } from "@/api";
import type { Architecture, Resource } from "./status";
export const Lineup = styled.div`
  display: flex;
  align-items: center;
  gap: 12px;

  justify-content: space-between;
  flex-wrap: wrap;
`;

export type Reports = { arch: Resource<Architecture>; problems: Resource<Problem[]> };
export const acceptedLabel = "Accepted flaws";

export function PartialChecks({ skipped }: { skipped: string[] }) {
  if (!skipped.length) return null;
  const reason = `Automatic checks skipped these rules: ${skipped.join(", ")}`;
  return <small title={reason}> (partial)</small>;
}
