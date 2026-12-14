// The repository as `linter-view` tells it.

export type Problem = {
  path: string;
  line: number | null;
  rule: string;
  message: string;
  hint: string | null;
  new: boolean;
};

/** `sure`: it is that file, and not just something in its package. */
export type Link = { file: File; count: number; sure: boolean };

/** A layer, and the directory of it a file is in. */
export type Place = { layer: string; instance: string };

export type File = {
  path: string;
  lines: number;
  test: boolean;
  /** Outermost first: the package, then what is inside it. */
  places: [Place, ...Place[]];
  /** The innermost layer, with those around it. */
  layer: string;
  cluster: number | null;
  uses: Link[];
  usedBy: Link[];
};

export type Repo = {
  name: string;
  /** As the spec has them, the most generic first. */
  layers: string[];
  /** The package each is around: the one whose files the others name most. */
  clusters: string[];
  files: File[];
  byPath: Map<string, File>;
};

type Told = Pick<File, "path" | "lines" | "test" | "cluster"> & { places: [string, string][] };

type Data = Pick<Repo, "name" | "layers"> & {
  files: Told[];
  /** From, to, how often, whether it is that very file: flat, for there are many. */
  links: number[];
};

// linter:allow once -- the page and its server each name the address between them
/** Where the server tells it. */
export const DATA = "/data.json";
// linter:allow once -- as above
export const PROBLEMS = "/problems.json";

const NONE = "no layer";

/** The repository as it is now; an error is what is wrong with its spec. */
export async function load(): Promise<Repo> {
  const { links, files: told, layers, ...rest } = (await read(DATA)) as Data;
  const files = told.map(({ places: pairs, ...file }): File => {
    let around = "";
    const places = pairs.map(([name, instance]) => {
      around = around ? `${around} / ${name}` : name;
      return { layer: around, instance };
    });
    const [first = { layer: NONE, instance: NONE }, ...inner] = places;
    const layer = around || NONE;
    return { ...file, layer, places: [first, ...inner], uses: [], usedBy: [] };
  });
  for (let at = 0; at < links.length; at += 4) {
    const [from, to] = [files[links[at] ?? -1], files[links[at + 1] ?? -1]];
    const [count, sure] = [links[at + 2] ?? 0, links[at + 3] === 1];
    if (!from || !to) continue;
    from.uses.push({ file: to, count, sure });
    to.usedBy.push({ file: from, count, sure });
  }
  const byPath = new Map(files.map((file) => [file.path, file]));
  return { ...rest, layers: [...layers, NONE], clusters: centers(files), files, byPath };
}

function centers(files: File[]): string[] {
  const named: Map<string, number>[] = [];
  for (const { cluster, places, usedBy } of files) {
    if (cluster === null) continue;
    const packages = (named[cluster] ??= new Map<string, number>());
    const count = usedBy.reduce((sum, link) => sum + link.count, 0);
    packages.set(places[0].instance, (packages.get(places[0].instance) ?? 0) + count);
  }
  const most = (packages: Map<string, number>) => [...packages].sort(([, a], [, b]) => b - a)[0];
  return named.map((packages) => most(packages)?.[0] ?? "");
}

/** What is wrong with it: this runs every rule, and whatever tools the spec names. */
export async function check(): Promise<Problem[]> {
  return (await read(PROBLEMS)) as Problem[];
}

async function read(path: string): Promise<unknown> {
  const answer = await fetch(path);
  if (!answer.ok) throw new Error(await answer.text());
  return answer.json();
}
