# Goal

An agent that writes code here follows the rules: the architecture is written down, the code is held to it,
and agents see to both.

Four domains, in `domain/`. Each uses what those before it made, and knows nothing of those after it:

1. **parsing** gets code and manifests, and reads them: the same tree for every language.
2. **indexing** keeps what was read, links it, and finds it again: signatures, context, what uses what,
   what is about a question, what was noted.
3. **linting** holds what is indexed to the spec: the rules, the catalog of them, and what they find.
4. **workflows** defines tasks and skills and tracks agent progress through each workflow.

Two binaries live in `apps/`. `linter` checks and describes code in the terminal and web UI, with
`search`, `docs` and `workflow` subcommands. `mcp` serves tools to agents.

What that needs:

1. **See.** Tools that give an agent the code as context: what is there, in signatures; what is about
   a question; what uses what; what is like this already.
2. **Describe.** `arch.spec` says what each folder is, what is in it and what it may use. It is what an
   agent reads first, and the linter holds every change to it.
   Its goal is to define the architecture. A perfect one is where things can be added and removed, and
   nothing has to be modified: so the spec says where things go, how they have to be and from where they
   may be used, and then stays as it is. It lists nothing of what is there today, and does not say which
   libraries are taken.
3. **Work.** Workflows that take an agent step by step through setting up, designing and refactoring.

## Workflows

Agents develop software here by following workflows. Everything is in `domain/workflows/workflow/`, in three
kinds of file:

- A **skill** explains how something works or how to do it well. Reading it changes nothing.
- A **task** is one job for one agent, with one result. It has a goal as a to-do list, a scope, a condition
  that tells when it applies, evidence of completion and the skills it needs.
- A **workflow** puts tasks in order for one situation: `start_new`, `start_existing`, `design`, `refactor`.

The user's agent follows the [guide](domain/workflows/workflow/guide.md). Each run freezes its tasks
and skills and records evidence by position. Only a person can approve a setup proposal in the UI
or with `linter workflow approve RUN POSITION`. The original briefs and skills remain in
`domain/workflows/team/` and `domain/workflows/skills/` for reference. Nothing here calls a model.

## Documents

`linter init` creates local storage and ignores `/arch/` in Git.
`linter seed` installs the bundled skills, tasks, workflows and document templates in `arch/arch.db`.
Reseeding replaces skills and tasks with matching bundled IDs. Existing runs keep their snapshots.
Start `start_new` for an empty project or `start_existing` for existing code. Interview the user
before writing the goal. Apply the approved spec through the setup workflow.

The database stores Markdown. Read documents with `docs_read` and template requirements
with `docs_templates_read`. A note describes one file. Goals, objectives and processes can stand alone.
Link files or a package when changes should require review. A full workflow cannot finish while a
linked document is stale.

## Tools

Define each operation once in its domain, including its inputs and purpose. The CLI, MCP and UI
use those contracts.

Each endpoint owns its request, validation, handler and response encoding in one module.
Each frontend feature owns its API calls, state, components and styles. Pages compose features.
Share only what has multiple users. Keep domain decisions in the domain.

What is certain is told apart from what may be so by its name alone: the type of a value is often written nowhere.

## Principles

What is *shown* may be ranked, and says that it is. What is *judged* by a rule is exact.

1. **The core knows no language and no rule.** It reads the spec, builds the graph, runs
   modules, prints findings. Everything else is a module loaded at run time.
2. **A language is a file.** One TOML: a tree-sitter grammar (WASM), by URL and SHA-256, one
   query that names declarations and references, and how imports become files. What a package
   says of itself is read by a pack: one WASM module for one package manager, given the text.
   Supporting either changes no crate.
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
7. **Exact or absent.** What is known comes from syntax, a manifest or the spec. No lists of known
   names, no conventions taken for granted, no nearest match: what is not certain is
   `unknown`, and no rule concludes anything from it.
8. **What is let off says why, where it is.** `linter:allow nesting -- <why>` in a comment, in
   any language, for the declaration, statement or line it is at; `linter:allow-file` for all
   of it. Without a reason, of no known rule, or with nothing to let off, it is a finding
   itself. What has no place for a comment, as a directory, is an `except` in the spec.
9. **The spec is locked.** `linter lock` pins the spec and remote modules by SHA-256. Back up
   `arch/arch.db` locally. It holds locks, accepted findings and workflow state alongside the index.
   Legacy `arch.lock` and `arch.accepted` apply only when their respective database records are absent.
10. **This repository obeys its own `arch.spec`**, from the first version on.

## Use

```sh
nix develop                                        # or: cmake, node, the toolchain in rust-toolchain.toml
cargo modules                                      # rules and packs, as WASM
npm --prefix apps/linter/ui install && npm --prefix apps/linter/ui run build
cargo build --release
linter lock && linter check                        # hold a repository to its arch.spec
linter place <path>                                # what a file is held to, before it is written
linter overview                                    # the whole project: its layers, what each is for and uses
linter search init && linter search explore "<question>" # an index, and the code a question is about
mcp                                                # all of it, for an agent of yours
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

`linter overview` says what there is and what each is for: that is written in `arch.spec`, beside what
it is held to.

## Search

Measured first, over 930 titles of commits, by the files they touched, and 240 of them asked in other
words; the right file among the first five:

| | as written | in other words |
|---|---|---|
| by the words | 82% | 50% |
| and by what they mean, with a model of 64 MB | 84% | 61% |

A model of 195 MB did better still, a hundred times slower. To rank by what is connected changed
nothing. For `like`, no model did better than words.

## Next

- Not C: what its macros mean is for its compiler to know. Not Ruby: whether `class A`
  makes a class or adds to one that is there is known only when it runs
- The type of a value, where it is written: of the calls in tokio that may be of its own methods, that
  would place 8 in 100 more. Until then they are told as `maybe`, by name alone

## Not doing

Formatting, type checking, or what a language's own linter does well: run that linter
from a rule instead.
