import { acceptedLabel, Lineup, type Reports } from "@/_components/report";
import { useState } from "react";
import Alert from "@mui/material/Alert";
import Button from "@mui/material/Button";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import TextField from "@mui/material/TextField";
import { Status, unavailable, type Architecture, type Resource } from "@/_components/status";
export function Findings({
  arch,
  problems,
  accepted,
  skipped,
}: Reports & { accepted: boolean; skipped: string[] }) {
  const [query, set] = useState("");
  const [limit, more] = useState(100);
  const matches = (text: string) => text.toLowerCase().includes(query.trim().toLowerCase());
  const rows = problems.data?.filter(
    (p) => p.known === accepted && matches([p.path, p.message, p.rule, p.hint].join(" ")),
  );
  return (
    <div className="sheet">
      <Tabs value={accepted ? 1 : 0}>
        <Tab label="Issues" href="#/issues" />
        <Tab label={acceptedLabel} href="#/issues/accepted" />
      </Tabs>
      {skipped.length > 0 && (
        <Alert severity="info">
          Automatic checks skip rules that run programs. Skipped rules include {skipped.join(", ")}.
        </Alert>
      )}
      <TextField
        label="Search by rule, path or message"
        type="search"
        value={query}
        onChange={(e) => {
          set(e.target.value);
          more(100);
        }}
      />
      {accepted && <Accepted arch={arch} matches={matches} />}
      {!rows ? (
        <Status error={problems.error ?? unavailable(arch)} />
      ) : (
        <div className="card">
          <h3>
            {rows.length.toLocaleString()} {accepted ? "accepted flaws" : "open issues"}
          </h3>
          {rows.slice(0, limit).map((p, i) => (
            <article key={i} className="row">
              <Lineup className="lineup">
                <code>{p.rule}</code>
                <small>arch.spec · {p.spec}</small>
              </Lineup>
              <a href={`#/layers/${encodeURIComponent(p.path)}`}>
                {p.path}
                {p.line && `:${p.line}`}
              </a>
              <p>{p.message}</p>
              {p.rule === "docs" && <a href="#/docs">Review documents</a>}
              {p.hint && <small>{p.hint}</small>}
            </article>
          ))}
          {rows.length > limit && (
            <Button
              onClick={() => {
                more(limit + 100);
              }}
            >
              Show more
            </Button>
          )}
        </div>
      )}
    </div>
  );
}

function Accepted({
  arch,
  matches,
}: {
  arch: Resource<Architecture>;
  matches: (text: string) => boolean;
}) {
  const records = arch.data?.accepted;
  if (!Array.isArray(records) || !records.length) return null;
  const filtered = records.filter((p) => matches([p.rule, p.path, p.message].join(" ")));
  return (
    <details className="card" open={!arch.data?.locked}>
      <summary>Accepted in arch.db ({filtered.length})</summary>
      {filtered.map(({ rule, path, message }, i) => (
        <article className="row" key={i}>
          <code>{rule}</code> · {path}
          <p>{message}</p>
        </article>
      ))}
    </details>
  );
}
