import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";

import { Map, type Picked } from "./view/map/map";
import type { Grouping } from "./model/box";
import { arrange, type Layout } from "./model/layout";
import { check, type File, load, type Problem, type Repo } from "./model/repo";
import { hues, theme } from "./model/theme";
import { splits, strays } from "./model/home";
import { Inside } from "./view/panel/box";
import { About, Files } from "./view/panel/file";
import { Header } from "./view/panel/header";
import { Layers } from "./view/panel/layer";
import { Legend } from "./view/panel/legend";
import { Problems } from "./view/panel/problem";
import { Splits } from "./view/panel/split";
import { Strays } from "./view/panel/stray";

export function App() {
  const [repo, setRepo] = useState<Repo | null>(null);
  const [problems, setProblems] = useState<Problem[] | null>(null);
  const [wrong, setWrong] = useState<string | null>(null);
  const look = useCallback(() => {
    const fail = (error: unknown) => {
      setWrong(String(error));
    };
    load().then(setRepo, fail);
    // The rules take as long as the tools the spec has them run: the map does not wait.
    check().then(setProblems, fail);
  }, []);
  useEffect(look, [look]);
  const again = () => {
    setWrong(null);
    setProblems(null);
    look();
  };
  if (wrong !== null) return <pre className="wrong">{wrong}</pre>;
  return repo && <Look repo={repo} problems={problems} onReload={again} />;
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
  const paint = useMemo(() => ({ dark, ...theme(colors) }), [colors, dark]);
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
          <Map {...{ layout, wrong }} theme={paint} picked={{ file, box }} onPick={pick} />
          <Legend hues={colors} hidden={hidden} onHidden={setHidden} />
        </div>
        <aside>
          {query ? (
            <Found repo={repo} query={query} onSelect={open} />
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

/** The map in words, or what is looked at; then what is wrong there. */
function Beside({ repo, layout, problems, by, file, box, onSelect }: BesideProps) {
  const open = (file: File | null) => {
    onSelect(file?.path ?? "");
  };
  const told = <Told key="told" {...{ repo, problems, at: file ?? box, onSelect }} />;
  if (file) return [<About key="file" file={file} onSelect={open} />, told];
  if (box) return [<Inside key="box" box={box} onSelect={open} onPackage={onSelect} />, told];
  if (by === "package") return [<Layers key="layers" {...{ layout, onSelect }} />, told];
  return [<Parts key="parts" repo={repo} onSelect={open} />, told];
}

type ToldProps = {
  repo: Repo;
  problems: Problem[] | null;
  at: File | { files: File[] } | null;
  onSelect: (path: string) => void;
};

/** What is wrong, and what may be out of place: in all, or in what is looked at. */
function Told({ repo, problems, at, onSelect }: ToldProps) {
  const lost = useMemo(() => strays(repo), [repo]);
  const files = at && ("path" in at ? [at] : at.files);
  const here = new Set(files?.map((file) => file.path));
  const within = (path: string) => !files || here.has(path);
  return (
    <>
      <Problems
        title={files ? "problems here" : "problems"}
        problems={problems?.filter((problem) => within(problem.path)) ?? null}
        onSelect={onSelect}
      />
      <Strays
        strays={lost.filter((stray) => within(stray.file.path))}
        onSelect={(file) => {
          onSelect(file.path);
        }}
      />
    </>
  );
}

function Parts({ repo, onSelect }: { repo: Repo; onSelect: (file: File) => void }) {
  const split = useMemo(() => splits(repo), [repo]);
  return <Splits parts={repo.clusters.length} splits={split} onSelect={onSelect} />;
}

type FoundProps = { repo: Repo; query: string; onSelect: (file: File | null) => void };

/** The files whose path has every word of `query`. */
function Found({ repo, query, onSelect }: FoundProps) {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const found = repo.files.filter(({ path }) => {
    const text = path.toLowerCase();
    return words.every((word) => text.includes(word));
  });
  return (
    <section className="fill">
      <h2>{found.length.toLocaleString()} files</h2>
      <Files files={found} onSelect={onSelect} />
    </section>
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
