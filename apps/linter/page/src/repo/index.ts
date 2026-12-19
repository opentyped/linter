// The repository as the page has it: its files, what each uses, and what is wrong with them.

import type * as map from "./map";
import type { Finding } from "./report";

/** Something wrong; `known` when it was accepted before, and is not new. */
export type Problem = Finding & { known: boolean };

/** `sure`: it is that file, and not just something in its package. */
export type Link = { file: File; count: number; sure: boolean };

export type File = Omit<map.File, "places"> & {
  /** Outermost first: the package, then what is inside it. */
  places: [map.Place, ...map.Place[]];
  /** The innermost layer, with those around it. */
  layer: string;
  /** The package it is in. */
  home: string;
  uses: Link[];
  usedBy: Link[];
};

export type Repo = Omit<map.Map, "files" | "links"> & {
  /** The package each is around: the one whose files the others name most. */
  clusters: string[];
  files: File[];
  byPath: Map<string, File>;
};
