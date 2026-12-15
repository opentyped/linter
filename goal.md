# Goal

Agents that build software well need three things they do not have: to see a codebase whole, to have
its architecture written down, and to be judged by it. This is those three, for any language.

1. **See.** Tools that give an agent the code as context: what is there, in signatures; what is about
   a question; what uses what; what is like this already.
2. **Describe.** `arch.spec` says what each folder is, what is in it and what it may use. It is what an
   agent reads first, and the linter holds every change to it.
3. **Judge.** *Architects*: agents that each know one thing, as layout or domains, and say what to
   improve. What one of them decides goes into `arch.spec`, so that it stays decided.

## Architects

One file each, as a language is one: `modules/architects/<name>.yaml`. It is data: no architect is
known to the program, and a project may bring its own.

```yaml
name: layout
about: Decides which folders there are, what is in each and what it may use.
after: [scope]                  # whose work has to hold before this one starts
reads: ["**"]                   # what its tools show it
writes: [arch.spec, goal.md]    # and what it may change
tools: [overview, outline, search, show, place, check, catalog, describe, add, lock]
skills: [layers, rust, typescript]
done:                           # held by the linter, not by what the agent says of itself
  files: [goal.md]
  rules: [owned, uses, tree]
  check: clean
brief: |
  Propose the layers, the most generic first, and what each may use. Ask the person which way
  things depend. Write the strictest rules that hold today.
```

`skills` are in `modules/skills/<name>/SKILL.md`: generic ones, and those of one language.

They work in an order, each on what the one before made certain:

1. **scope**: only what the project wrote is read. No dependency, no build, nothing generated.
2. **layout**: the folders, what is in each, what may use what, where what is built and shipped is
   said; `goal.md`; the rules that cannot be broken.
3. **domains**: what a large project is split into, by how generic each part is.
4. Then those that judge one thing each, in any order: duplicates, names, size, tests, delivery.

## Tools

The same over MCP and in the terminal, for any agent.

- `overview`: the project's folders, what `arch.spec` says each is, how large it is and what it uses
- `outline`: a folder or layer as its files and their signatures; about a tenth of the code
- `search`: code about a question, with what it calls and what calls it
- `show`: one thing, what it names and what names it
- `like`: what does the same as this function already
- `place`, `check`, and those that write a spec: `catalog`, `describe`, `add`, `lock`

## Principles

What is *shown* may be ranked, and says that it is. What is *judged* by a rule is exact.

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
linter outline <path or layer>                     # code without what is inside of it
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
arch.view              what was last seen of it: known problems, and what each layer uses
apps/                  products: what people and agents run
  linter/              check, place, lock, view, graph, mcp; plugin/ is how an agent has it
  view/                a page that shows files, what they use, clusters and problems
sdk/                   what loads modules, and puts together what they say; no terminal, no exit
  dsl/                 arch.spec: config/ one node of it, as a rule reads it, and spec/ all of it
  langs/               reads code: kind/ the words for it, lang/ grammars and queries → one tree
  packages/            reads manifests: package.wit, sdk/ what a pack is written with, host/ runs it
  graph/               both together: what is declared, what uses what; search and clusters
  rules/               runs rules: rule.wit, sdk/ what a rule is written with, host/ runs it
  workspace/           a repository under a spec, for any app: repo/, view/ (arch.view),
                       catalog/ (what a release has)
modules/               what is loaded at run time, and may come from anywhere
  languages/           one file, one language
  packs/               one directory, one package manager, one WASM module
  rules/               one directory, one rule, one WASM module
    arch/, code/, repo/  of any language: what may use what, what code is like, which files
    language/<name>/   a tool of that language, and what it says
packages/              generic, usable in any project: no idea what a spec is
  word/                case, globs over names
```

`dsl`, `langs` and `packages` know nothing of each other; `graph` uses the last two, `rules` all
three, `workspace` everything. A module uses what it is written with and the generic `packages/`.

## Next

In this order: an architect is only as good as what it sees.

1. `overview`, with what each folder is for, said in `arch.spec`; `outline` is there
2. `search`: by the words in the code, then by what is connected to what was found, then by a small
   model; and `like`, by the words too
3. Calls on a field or a value, as `self.cache.get()`: without them what is shown has holes
4. Architects and skills as files; `scope` first, then `layout`, then `domains`

Measured first. `search`, by the files that later commits touched: words alone do well where the
question has the code's own words, and a small model finds up to half as many again where it has not.
`like`, by known twins and blind grading: no model did better than words.

Later:

- C# and Kotlin, when their grammars read ordinary code: today's miss a file in twelve of EF Core
  and OkHttp. Not C: what its macros mean is for its compiler to know. Not Ruby: whether `class A`
  makes a class or adds to one that is there is known only when it runs
- Path aliases (`@/…`) for TypeScript
- What one architect found, kept for the next

## Not doing

Formatting, type checking, or what a language's own linter does well: run that linter
from a rule instead.
