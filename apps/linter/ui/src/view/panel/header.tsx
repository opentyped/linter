import type { Grouping } from "../../model/box";
import type { Problem, Repo } from "../../model/repo";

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
  const fresh = problems?.filter((problem) => problem.new).length ?? 0;
  const packages = new Set(repo.files.map((file) => file.places[0].instance));
  return (
    <header>
      <h1>{repo.name}</h1>
      <dl>
        {problems && <Count label="new problems" value={fresh} bad={fresh > 0} />}
        {problems && <Count label="known" value={problems.length - fresh} />}
        <Count label="packages" value={packages.size} />
        <Count label="files" value={repo.files.filter((file) => !file.test).length} />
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
