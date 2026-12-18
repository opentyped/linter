import type { Grouping } from "../repo/box";
import type { Problem, Repo } from "../repo/read";

type Props = {
  repo: Repo;
  problems: Problem[] | null;
  by: Grouping;
  onBy: (by: Grouping) => void;
  query: string;
  onQuery: (query: string) => void;
  onReload: () => void;
};

const GROUPINGS: [Grouping, string][] = [
  ["package", "Packages"],
  ["cluster", "Clusters"],
];

export function Header({ repo, problems, by, onBy, query, onQuery, onReload }: Props) {
  const fresh = problems?.filter((problem) => !problem.known).length ?? 0;
  // Tests are left out, as the map leaves them out.
  const code = repo.files.filter((file) => !file.test);
  const packages = new Set(code.map((file) => file.home));
  return (
    <header>
      <h1>{repo.name}</h1>
      <dl>
        {problems && <Count label="new problems" value={fresh} bad={fresh > 0} />}
        {problems && <Count label="known" value={problems.length - fresh} />}
        <Count label="packages" value={packages.size} />
        <Count label="files, tests aside" value={code.length} />
        <Count label="clusters" value={repo.clusters.length} />
      </dl>
      <div className="tools">
        <div role="group" aria-label="Group files by">
          {GROUPINGS.map(([one, label]) => (
            <button
              key={one}
              aria-pressed={one === by}
              onClick={() => {
                onBy(one);
              }}
            >
              {label}
            </button>
          ))}
        </div>
        <input
          type="search"
          placeholder="Find a file"
          aria-label="Find a file"
          value={query}
          onChange={(event) => {
            onQuery(event.target.value);
          }}
        />
        <button onClick={onReload}>Look again</button>
      </div>
    </header>
  );
}

function Count({ label, value, bad = false }: { label: string; value: number; bad?: boolean }) {
  return (
    <div className={bad ? "bad" : undefined}>
      <dt>{label}</dt>
      <dd>{value.toLocaleString()}</dd>
    </div>
  );
}
