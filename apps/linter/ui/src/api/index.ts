// The repository as the page has it: its files, what each uses, and what is wrong with them.

import type { Schema } from "./http";

/** Something wrong; `known` when it was accepted before, and is not new. */
export type Problem = Schema["Finding"] & { known: boolean };

/** `sure`: it is that file, and not just something in its package. */
export type Tie = { file: File; count: number; sure: boolean };

export type File = Omit<Schema["File"], "places"> & {
  /** Outermost first: the package, then what is inside it. */
  places: [Schema["Place"], ...Schema["Place"][]];
  /** The innermost layer, with those around it. */
  layer: string;
  /** The package it is in. */
  home: string;
  uses: Tie[];
  usedBy: Tie[];
};

export type Repo = Omit<Schema["Map"], "files" | "ties"> & {
  /** The package each is around: the one whose files the others name most. */
  clusters: string[];
  files: File[];
  byPath: Map<string, File>;
};
