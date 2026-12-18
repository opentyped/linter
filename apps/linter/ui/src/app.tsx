import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";

import type { Grouping, Tie } from "./repo/box";
import { arrange, type Layout } from "./repo/layout";
import { check, type File, load, type Problem, type Repo } from "./repo/read";
import * as home from "./repo/home";
import { hues, theme } from "./repo/theme";
import { Header } from "./view/header";
import type { Picked } from "./view/map/draw";
import { Legend } from "./view/map/legend";
import { Map } from "./view/map/map";
import { Inside } from "./view/panel/box";
import { Clusters } from "./view/panel/cluster";
import { About } from "./view/panel/file";
import { Layers } from "./view/panel/layer";
import { Problems } from "./view/panel/problem";
import { Search } from "./view/panel/search";
import { Strays } from "./view/panel/stray";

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
          <Map {...{ layout, wrong }} theme={palette} picked={{ file, box }} onPick={pick} />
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

/** The map in words, or what is looked at; then what is wrong there, and what strays. */
function Beside({ repo, layout, problems, by, file, box, onSelect }: BesideProps) {
  const open = (file: File | null) => {
    onSelect(file?.path ?? "");
  };
  const files = file ? [file] : (box?.files ?? null);
  // A package has a box of its own, or one in each cluster its files are in.
  const openPackage = (tie: Tie) => {
    const found = home.box(layout.boxes, tie.files);
    if (found) onSelect(found.key);
  };
  return (
    <>
      {file ? (
        <About file={file} onSelect={open} />
      ) : box ? (
        <Inside box={box} onSelect={open} onTie={openPackage} />
      ) : by === "package" ? (
        <Layers {...{ layout, onSelect }} />
      ) : (
        <Clusters repo={repo} onSelect={open} />
      )}
      <Problems problems={problems} files={files} onSelect={onSelect} />
      <Strays repo={repo} files={files} onSelect={open} />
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
