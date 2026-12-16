# Goal

An agent that writes code here follows the rules: the architecture is written down, the code is held to it,
and agents see to both.

Four domains, in `domain/`. Each uses what those before it made, and knows nothing of those after it:

1. **parsing** gets code and manifests, and reads them: the same tree for every language.
2. **indexing** keeps what was read, links it, and finds it again: signatures, context, what uses what,
   what is about a question, what was noted.
3. **linting** holds what is indexed to the spec: the rules, the catalog of them, and what they find.
4. **architects** are agents, many at once: they describe a codebase, classify what is in it, and say what is wrong
   with it and how to split it. They run on any endpoint that speaks as OpenAI's does.

Four programs, in `apps/`, each by itself: `search` finds its way in a codebase, for people; `linter` checks and
describes, in the terminal and as a page; `architect` runs the agents; `mcp` has the tools of all three, for agents.

What that needs:

1. **See.** Tools that give an agent the code as context: what is there, in signatures; what is about
   a question; what uses what; what is like this already.
2. **Describe.** `arch.spec` says what each folder is, what is in it and what it may use. It is what an
   agent reads first, and the linter holds every change to it.
   Its goal is to define the architecture. A perfect one is where things can be added and removed, and
   nothing has to be modified: so the spec says where things go, how they have to be and from where they
   may be used, and then stays as it is. It lists nothing of what is there today, and does not say which
   libraries are taken.
3. **Judge.** *Architects*: agents that each know one thing, as layout or domains, and say what to
   improve. What one of them decides goes into `arch.spec`, so that it stays decided.

## Architects

One file each, as a language is one: `domain/architects/agents/<name>.yaml`. It is data: no architect is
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

`skills` are in `domain/architects/skills/<name>.md`: generic ones, and those of one language.

They work in an order, each on what the one before made certain:

1. **scope**: only what the project wrote is read. No dependency, no build, nothing generated.
2. **layout**: the folders, what is in each, what may use what, where what is built and shipped is
   said; `goal.md`; the rules that cannot be broken.
3. **domains**: what a large project is split into, by how generic each part is.
4. Then those that judge one thing each, in any order: duplicates, names, size, tests, delivery.

## Tools

The same over MCP and in the terminal, for any agent.

- `gaps`: every file that is not ignored, held against `arch.spec`: only the difference, to work through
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
9. **The spec is locked.** `arch.lock` pins the spec and every remote module by SHA-256.
   A changed spec fails until `linter lock` runs, so the change shows in the diff.
10. **This repository obeys its own `arch.spec`**, from the first version on.

## Use

```sh
nix develop                                        # or: cmake, node, the toolchain in rust-toolchain.toml
cargo modules                                      # rules and packs, as WASM
npm --prefix apps/linter/ui install && npm --prefix apps/linter/ui run build
cargo build --release
linter lock && linter check                        # hold a repository to its arch.spec
linter accept                                      # accept what is wrong now: later checks tell what is new
linter place <path>                                # what a file is held to, before it is written
linter overview                                    # the whole project: its layers, what each is for and uses
linter search "<question>" | like <name>          # code about something, and what is like something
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

`linter overview` says what there is and what each is for: that is written in `arch.spec`, beside what
it is held to.

## Next

In this order: an architect is only as good as what it sees.

1. Architects and skills as files; `scope` first, then `layout`, then `domains`

Measured first, over 930 titles of commits, by the files they touched, and 240 of them asked in other
words; the right file among the first five:

| | as written | in other words |
|---|---|---|
| by the words | 82% | 50% |
| and by `model`, a file of 64 MB | 84% | 61% |

A model of 195 MB did better still, a hundred times slower. To rank by what is connected changed
nothing. For `like`, no model did better than words.

Later:

- C# and Kotlin, when their grammars read ordinary code: today's miss a file in twelve of EF Core
  and OkHttp. Not C: what its macros mean is for its compiler to know. Not Ruby: whether `class A`
  makes a class or adds to one that is there is known only when it runs
- Path aliases (`@/…`) for TypeScript
- What one architect found, kept for the next
- The type of a value, where it is written: of the calls in tokio that may be of its own methods, that
  would place 8 in 100 more. Until then `may be used by` names them, by name alone

## Not doing

Formatting, type checking, or what a language's own linter does well: run that linter
from a rule instead.
