# Requirements

Reads the manifests of a project, the files its package managers read, and says what packages there are,
which are worked on together, where each thing a package needs comes from, and what names the project's
settings give its own files.

## What it is given

- **The project**: its root, and every file in it from the root, sorted, without those ignored. A text is read
  from the root; bytes that are not UTF-8 are replaced.
- **The languages**: each with its family (TypeScript and JavaScript share files), and, when it has packages:
  what a manifest is called (`*` is any text: `*.csproj`), what a workspace file is called where that is not a
  manifest (`go.work`), the kinds of alias files, each a list of names where one stands for the next
  (`tsconfig.json`, `jsconfig.json`), and a reader.
- **A reader**: a compiled module, loaded from its bytes; one that is not a reader is refused. It knows one
  manager's format; nothing else here does. Asked:
  - of a manifest, with the texts of the manifests it is under, nearest first: its name, the name code calls
    it, its version (stated, unstated or not known), its parent (none; the nearest workspace above; the
    manifest at a path, with a name and a version, as Maven's `<parent>`; one elsewhere), what it says as a
    workspace when it is one, its source and program directories, the names it offers after its own and the
    paths they lead to, how far its code reaches, its dependencies and its replacements;
  - of a dependency: the package, the name code calls it and whether the manifest renamed it, the version
    needed, its purpose, whether it is optional, its line, and its source: a registry; the project, by name
    (`workspace:^1.0`); together, from the workspace where it fits and else a registry (`"^1.2.0"`); a
    directory (`../wallet`); an address (a repository, an archive); inherited under a name
    (`serde.workspace = true`, `catalog:`); not known;
  - of a replacement: what replaces, for which version of the replaced (any, one, not known), and whether only
    where its own version fits (`[patch]`) or always (`replace`);
  - of a workspace file: member globs (`!` takes out; the last that matches decides), whether members are
    linked where they fit, what it offers to inherit and whether that is all, its replacements, and whether
    every member's replacements hold for all (`go.work`);
  - whether a version, or none, fits what is needed: yes, no or not known;
  - when it can, of an alias file: what it extends and refers to, beside it by path or in a package by name
    (`@org/tsconfig/base.json`), a base, names (`@/*` to `src/*`), and the files it covers (files, include,
    exclude). A path may be the asker's (`${configDir}`). Of a reader that cannot, each alias file says
    nothing.

A manifest, workspace file or alias file that cannot be read or understood, or a glob that is no glob, fails the
whole reading, naming the file.

## What it gives back

- **Packages**, one per manifest per family (`package.json` is one, not one per language): its language, its
  manifest, what that says with every path from the root and what it inherits filled in, the workspaces it may
  inherit from, nearest first, and whether its manager links members (yes, no, not known). Asked of one: its
  directory; whether it holds a path; whether it speaks a language (the same family); whether it is beside
  another (they share a workspace); the name code calls it (none is empty); whether every dependency says what
  code calls it; whether it is closed (what it does not offer leads nowhere); the paths a name offered after
  its own leads to; the program a file is of.
- **Workspaces**: each file's path and what it says, paths from the root.
- **Names of the project's own files**, by family: given a file, a text written in it and what tells whether a
  path is something, the one thing the text names, or nothing.

## Rules

**Paths** are from the root, with `.` and `..` followed: `a/b` and `../c/./d` is `a/c/d`; `a` and `../../b` is
`../b`. What a file writes is from its directory.

**Parents.** A manifest's parent is the manifest at that path, or of its own file name in that directory, whose
name and version agree when said. A manifest with parents in the project is read again with their texts. A
chain ends at a cycle or a parent outside the project.

**Workspaces** are manifests that say so (`[workspace]`) and workspace files. Members are packages of its family
whose directory a glob matches, `*` within one directory, or whose manifest is named by its own path: a
solution naming `src/App/App.csproj` has not the other manifests there. Members of a member that is a workspace
are members of both, however deep. Links are what all of a package's workspaces say; two that differ are two
managers, and it is not known.

**Inheriting.** A package inherits from the workspace its own manifest is, then along its parents; the nearest
parent is the deepest workspaces of its family above it. A dependency inherited under a name takes the source,
package, renaming and version of the first offer of that name, and keeps the name. One with no version takes
that of an offer of its package (Maven's `dependencyManagement`). Purpose is its own, else the offer's, else
use. Where what it may inherit is not all known (a parent outside, no workspace above, a cycle, a workspace
that does not offer all), a name not found makes an inherited source not known and an unstated version not
known.

**Sources**, of each dependency and of each replacement in its own manifest:
- by name in the project: the one package of that name beside it, else the one in the project; else not known;
- together: of none beside, a registry; of several, not known; of one, its directory when its version (or none)
  fits and members are linked, a registry when either is no, else not known; not known when its version is
  not known or none is needed;
- From a registry or not known, the replacements decide. For a package in no workspace they are its own; else
  those of the workspaces in the deepest directory that has its workspaces, of the manifests there, and, where
  one there is joint, of each member beside it. A member's own elsewhere count for nothing: Cargo takes
  `[patch]` from the root alone. Only one to a directory or an address counts. It holds for the version it
  names written the same, for any when it names none; when fitting, only if the replacement's version fits the
  one needed. The first that holds gives its source; one that may hold makes it not known.
- One that lands where a package of its family is, not renamed and called something, is called what that
  package calls itself: `wallet = { path = "../wallet" }` whose library is `wallet_core` is `wallet_core`.

**Offered names.** `pkg/utils` asks `utils`; the package itself is the empty name. An exact name beats any
pattern; else the most text before `*`; then the longer pattern: `./a/*.js` before `./a/*`. `*` in the paths
is what it stood for. A name that leads nowhere (`null`) gives no path, which is not the same as no name.

**Programs.** A file below a program directory is the program of its first part up to `/` or `.`:
`src/bin/tool.rs` and `src/bin/tool/main.rs` are `src/bin/tool`.

**Alias files.** A directory has at most one of each kind, the first name of its list. A file's settings are
its own, else those of what it extends, the last extended first (`["a", "b"]` takes from `b`), however deep;
names come whole from the first that has them; base, files, include and exclude each from the first that says.
What it extends is beside it (`./base` is `./base` or `./base.json`) or under the project package whose name
leads it, the longest; one outside the project is passed over, and a cycle ends. Name paths are from the base
when there is one, else from the file that wrote them; the rest from the file that wrote them; the asker's
from the asking file. It covers the files it lists, else what include matches, else all below it; never what
exclude matches, unless listed. A file is spoken for by the settings themselves when they have no references
or cover it; else by the references that cover it; else, when they have no names, by all; else by themselves.
What it refers to is found as what it extends is; references of references are not followed.

**Naming.** The best-fitting name decides, as offered names do; of two as good, the first written (Foundry
takes the last). `@/b/c` with `@/*` to `src/*` is `src/b/c`. A name leading nowhere gives nothing. With none
fitting, the text below the base: `b/c` with base `app` is `app/b/c`; with no base, nothing: `react` is a
package. Kinds are asked in order. In each, the nearest directory, the file's own first, with one of that kind;
each that speaks for the file tries its paths in order and answers with the first that is something; they must
agree. A kind with none near, no answer, or answers that disagree leaves it to the next.

## Not required

Packages outside the project, installed or published: what they say is not known, and is not read. Lines,
optional, reach and purpose are passed on as the reader says them, but for purpose's default.
