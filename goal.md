# Goal

One tool that holds any codebase, in any language, to a written architecture.

`arch.spec` says what the layers are, what may depend on what, and what the code in each
layer looks like. The linter checks it and says what is wrong, precisely enough for an
agent to fix it. The spec changes when the architecture does, on purpose and in review.

## Principles

1. **The core knows no language and no rule.** It reads the spec, builds the graph, runs
   modules, prints findings. Everything else is a module loaded at run time.
2. **A language is a file.** One TOML: a tree-sitter grammar (WASM), by URL and SHA-256, one
   query that names declarations and references, and how imports become files. What a package
   says of itself is read by a pack: one WASM module for one package manager, given the text.
   Supporting either changes nothing in `sdk/`.
3. **Every language is the same to a rule.** Declarations are a closed set of kinds, code a
   closed set of shapes, one tree. A language file covers each one or says the language
   has none; a grammar's own names never reach a rule.
4. **A rule is one WASM module that does one thing.** It gets file paths and its
   configuration from the spec, and returns findings. It reads the repository, never
   writes it, has no network, and runs a program (eslint, clippy) only when the spec
   names that program.
5. **The spec is URLs plus configuration.** `rule "each" "https://…/each.wasm"`, then
   `each "trait" { has "method" max=10 }`. Unknown settings are errors, not ignored.
6. **The graph is shared.** Built once per run, read by every rule, and searchable by
   agents: symbols, dependencies, dependents, clusters. 
7. **Exact or absent.** A fact comes from syntax, a manifest or the spec. No lists of known
   names, no conventions taken for granted, no nearest match: what is not certain is
   `unknown`, and no rule concludes anything from it.
8. **What is let off says why, where it is.** `linter:allow nesting -- <why>` in a comment, in
   any language, for the declaration, statement or line it is at; `linter:allow-file` for all
   of it. Without a reason, of no known rule, or with nothing to let off, it is a finding
   itself. What has no place for a comment, as a directory, is an `except` in the spec.
9. **The spec is locked.** `arch.lock` pins the spec and every remote module by SHA-256.
   A changed spec fails until `linter lock` runs, so the change shows in the diff.
10. **This repository obeys its own `arch.spec`**, from the first version on.

## Use

```sh
nix develop                                        # or: cmake, node, the toolchain in rust-toolchain.toml
cargo modules                                      # rules and packs, as WASM
npm --prefix apps/view/ui install && npm --prefix apps/view/ui run build
cargo build --release
linter lock && linter check                        # hold a repository to its arch.spec
linter view                                        # keep arch.view: --accept takes what is wrong now as known
linter place <path>                                # what a file is held to, before it is written
linter graph find|show|clusters                    # look into it
linter init|catalog|describe <name>|add <name>      # begin a spec, and see and take in what a release has
linter mcp                                         # the same, for agents
linter-view                                        # the same, as a page
```

## Vocabulary

- **layer**: a name for a set of paths. `packages/*` is one layer with an *instance* per
  directory. Layers nest: inside `apps/server`, `models`, `usecase` and `api`.
- **node**: something declared: file, module, struct, trait, function, method…
  Kinds follow [codegraph](https://github.com/colbymchenry/codegraph).
- **reference**: one node naming another: an import, a call, a path, a manifest dependency.
- **finding**: path, line, what is wrong, how to fix it.

A dependency is judged where two layers part. `apps/server/src/api` using `sdk/base` is
`apps` using `sdk`; using `apps/server/src/models` is `api` using `models`.

## Folders

```text
arch.spec, arch.lock   this repository's architecture, and what it is locked to
arch.view              what was last seen of it: known problems, uses, clusters
apps/                  products: what people and agents run
  linter/              check, place, lock, view, graph, mcp
  view/                a page that shows files, what they use, clusters and problems
sdk/                   what loads modules, and puts together what they say; no terminal, no exit
  dsl/                 arch.spec: config/ one node of it, as a rule reads it, and spec/ all of it
  langs/               reads code: kind/ the words for it, lang/ grammars and queries → one tree
  packages/            reads manifests: package.wit, sdk/ what a pack is written with, host/ runs it
  graph/               both together: what is declared, what uses what; search and clusters
  rules/               runs rules: rule.wit, sdk/ what a rule is written with, host/ runs it
  workspace/           a repository under a spec, for any app: repo/, view/ (arch.view)
modules/               what is loaded at run time, and may come from anywhere
  languages/           one file, one language
  packs/               one directory, one package manager, one WASM module
  rules/               one directory, one rule, one WASM module
    arch/, code/, repo/  of any language: what may use what, what code is like, which files
    language/<name>/   a tool of that language, and what it says
packages/              generic, usable in any project: no idea what a spec is
  word/                case, globs over names
  louvain/             communities in a graph
  fetch/               a URL or path → bytes, pinned by SHA-256, cached
  document/            what a TOML or JSON file says, and on which lines
```

`dsl`, `langs` and `packages` know nothing of each other; `graph` uses the last two, `rules` all
three, `workspace` everything. A module uses what it is written with and the generic `packages/`.

## First version

- [x] `linter check` passes on this repository with this repository's spec
- [x] `linter graph` finds symbols, dependencies, dependents and clusters
- [x] Rust, TypeScript, JavaScript, Python, Go, Java, PHP, Elixir, Solidity, Scala, Dart. One program
      in each gives the same nodes, code and references, but for what a language says it has not,
      and a large repository of each is read but for a file in a hundred: Django, VS Code,
      Laravel, Guava, Express, Kubernetes, Phoenix, OpenZeppelin, Play, Flutter's packages

## Next

- C# and Kotlin, when their grammars read ordinary code: today's miss a file in twelve of EF Core
  and OkHttp. Not C: what its macros mean is for its compiler to know. Not Ruby: whether `class A`
  makes a class or adds to one that is there is known only when it runs
- Path aliases (`@/…`) for TypeScript
- Presets: starting specs for a server, a library, a React app, an ML project
- An agent that reads a codebase and proposes its spec
- Receiver types, so that `wallet.save()` becomes an edge

## Not doing

Formatting, type checking, or what a language's own linter does well: run that linter
from a rule instead.
