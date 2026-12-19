import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";

import { Header } from "./header";
import { Canvas } from "./map/canvas";
import type { Picked } from "./map/draw";
import { arrange, type Layout } from "./map/layout";
import { Legend } from "./map/legend";
import { type Grouping, home } from "./map/tree";
import { Inside } from "./panel/box";
import { Clusters } from "./panel/cluster";
import { About } from "./panel/file";
import { Layers } from "./panel/layer";
import { Problems } from "./panel/problem";
import { Pulls } from "./panel/pull";
import { Search } from "./panel/search";
import type { File, Problem, Repo } from "./repo";
import type { Neighbor } from "./repo/neighbor";
import { check, load } from "./repo/read";
import { hues, theme } from "./theme";

export function App() {
  const [repo, setRepo] = useState<Repo | null>(null);
  const [problems, setProblems] = useState<Problem[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const look = useCallback(() => {
    const showError = (reason: unknown) => {
      setError(String(reason));
    };
    load().then(setRepo, showError);
    // The rules take as long as the tools the spec has them run: the map does not wait.
    check().then(setProblems, showError);
  }, []);
  useEffect(look, [look]);
  const reload = () => {
    setError(null);
    setProblems(null);
    look();
  };
  if (error !== null) return <pre className="wrong">{error}</pre>;
  return repo && <Look repo={repo} problems={problems} onReload={reload} />;
}

// The address says what is looked at: `#clusters`, `#src/main.rs`, `#sdk/graph`.
const address = decodeURIComponent(location.hash.slice(1));

type LookProps = { repo: Repo; problems: Problem[] | null; onReload: () => void };

function Look({ repo, problems, onReload }: LookProps) {
  const [by, setBy] = useState<Grouping>(address === "clusters" ? "cluster" : "package");
  const [hidden, setHidden] = useState<ReadonlySet<string>>(new Set());
  const [at, setAt] = useState(address);
  const [query, setQuery] = useState("");
  const dark = useSyncExternalStore(watchDark, isDark);

  const colors = useMemo(() => hues(repo), [repo]);
  // The colors are the page's, which change with `dark`.
  const palette = useMemo(() => ({ dark, ...theme(colors) }), [colors, dark]);
  const layout = useMemo(() => arrange(repo, by, hidden), [repo, by, hidden]);
  const wrong = useMemo(() => new Set(problems?.map((problem) => problem.path)), [problems]);

  const file = repo.byPath.get(at) ?? null;
  const box = file ? null : (layout.boxes.find((box) => box.key === at) ?? null);
  const select = (to: string) => {
    setAt(to);
    history.replaceState(null, "", to ? `#${encodeURIComponent(to)}` : location.pathname);
  };
  const pick = ({ file, box }: Picked) => {
    select(file?.path ?? box?.key ?? "");
  };
  const open = (file: File | null) => {
    select(file?.path ?? "");
  };
  return (
    <>
      <Header {...{ repo, problems, by, query, onReload }} onBy={setBy} onQuery={setQuery} />
      <main>
        <div className="stage">
          <Canvas {...{ layout, wrong }} theme={palette} picked={{ file, box }} onPick={pick} />
          <Legend hues={colors} hidden={hidden} onHidden={setHidden} />
        </div>
        <aside>
          {query ? (
            <Search repo={repo} query={query} onSelect={open} />
          ) : (
            <Beside {...{ repo, layout, problems, by, file, box }} onSelect={select} />
          )}
        </aside>
      </main>
    </>
  );
}

type BesideProps = Picked & {
  repo: Repo;
  layout: Layout;
  problems: Problem[] | null;
  by: Grouping;
  onSelect: (to: string) => void;
};

/**
 * The map in words, or what is looked at; then what is wrong there, and the files other packages
 * pull on.
 */
function Beside({ repo, layout, problems, by, file, box, onSelect }: BesideProps) {
  const open = (file: File | null) => {
    onSelect(file?.path ?? "");
  };
  const files = file ? [file] : (box?.files ?? null);
  // A package has a box of its own, or one in each cluster its files are in.
  const openPackage = (neighbor: Neighbor) => {
    const found = home(layout.boxes, neighbor.files);
    if (found) onSelect(found.key);
  };
  return (
    <>
      {file ? (
        <About file={file} onSelect={open} />
      ) : box ? (
        <Inside box={box} onSelect={open} onNeighbor={openPackage} />
      ) : by === "package" ? (
        <Layers {...{ layout, onSelect }} />
      ) : (
        <Clusters repo={repo} onSelect={open} />
      )}
      <Problems problems={problems} files={files} onSelect={onSelect} />
      <Pulls repo={repo} files={files} onSelect={open} />
    </>
  );
}

const DARK = matchMedia("(prefers-color-scheme: dark)");
const isDark = () => DARK.matches;

function watchDark(changed: () => void) {
  DARK.addEventListener("change", changed);
  return () => {
    DARK.removeEventListener("change", changed);
  };
}
