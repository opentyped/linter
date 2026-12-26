# linter

Holds a repository to an architecture that is written down. `arch.spec` says which layers there are,
what each may use and what its code looks like; the linter says where that is not so.

```kdl
layer "packages" "packages/*" { uses }
layer "apps" "apps/*" {
    uses "packages"
    each "function" { lines max=50 }
}
confine "std::process::Command" { to "apps" }
cycles "files"
```

Rust, TypeScript, JavaScript, Python, Go, Java, Kotlin, C#, PHP, Elixir, Solidity, Scala and Dart. Every
rule is a WASM module of its own, pinned by its SHA-256. A name it cannot be sure of is unknown, and
nothing is said of it.

## With an agent

This is all there is to install. In Claude Code:

```
/plugin marketplace add opentyped/linter
/plugin install arch@opentyped
```

In Codex:

```sh
codex plugin marketplace add opentyped/linter
codex plugin add arch@opentyped
```

It brings the programs, tools to ask them, a skill, and a check before the agent says it is done. Then
ask for what you want: *"set up an architecture for this repository"*, *"domain code may not use the
database"*, *"why does `linter check` complain?"*

`apps/mcp/plugin` is an [Agent Plugin](https://agent-plugins.org): others that load those can have it
too. For one that only speaks MCP, install the programs as below and give it the command `mcp`.

### MCP tools

Find code with `code_search(query="payment retry")`. Copy a result’s `target` into
`code_expand(targets=["src/pay.ts:42"])` to read it or `code_impact(targets=["src/pay.ts:42"])`
to trace consumers and tests. Use `code_outline(targets=["src"], kind="function")` for all functions under a package.
If you already know a symbol, go straight to `code_expand(targets=["Wallet::pay"])`.
Depth 0 includes selected source and surrounding signatures. Each extra level (up to 3)
includes source for resolved dependencies, with signatures at the next boundary.

```text
code_search(query, within?, limit?, offset?)
code_outline(targets: string[], kind?: string, depth?, offset?)
code_expand(targets: string[], depth?, offset?)
code_impact(targets: string[], depth?, offset?)
arch_overview(path?)    arch_dependencies(path?)
arch_rules(names?: string[])    arch_check(paths?)
docs_read(id?, path?, package?, stale?)
docs_save(id, template, body, files?, package?, revision?)
docs_templates_read(id?)
workflow_start(name, request, mode?)    workflow_status(run?)
workflow_mark(run, position, status, note?)    workflow_apply(run)
catalog_read(kind?, id?)    catalog_save(item)
```

The four code tools return compact JSON. Each file groups items by path.

```json
{"files":[{"path":"src/pay.ts","items":[{"target":"src/pay.ts:42","label":"retry(id: string)","role":"match","line":42}]}]}
```

Copy `target` as returned (`path` or `path:line`). Labels include signatures. Roles are lowercase,
such as `dependency`, `consumer`, `possible` or `test`. Optional `source` is raw code without
line numbers. `line` gives its first line. Read any `notice` and pass `next` as `offset` when present.

Use `code_search(query="entrypoint")` for conventional program starts. Add a package
name or set `within` to narrow results. Use a qualified name such as `Level::Entrypoint`
for an exact declaration. Keyword and structural search work offline. Running
`linter search init` adds embedding matches.

Skills owns lessons and groups. Workflows owns tasks, workflow definitions and runs.
Use `catalog_read` before `catalog_save` to edit definitions for future runs.
MCP has no delete tool or legacy aliases. CLI names are unchanged.

### Dependency direction

Use `arch_dependencies()` or `linter dependencies` for the layer graph and declared order.
An arrow points from the caller to the dependency. Pass an existing file or directory with
`arch_dependencies(path="apps/linter/src")` or `linter dependencies apps/linter/src` to see both
incoming and outgoing references with a source line for each pair. File pairs are limited to
60 per view. MCP shortens long responses after 40,000 bytes. Narrow the path for details. The graph omits tests and separates resolved
declarations from file-only references. A self-edge crosses instances of the same layer.

The tool runs the configured `uses`, `flow` and `cycles` checks against the locked spec without
executing repository programs. Follow the reported code and spec locations, correct the dependency,
then rerun the same query. A missing local `uses` check leaves that boundary unconstrained by
that rule. Other constraints may still apply.

### Project documents

Use `docs_read()` to list documents and package manifests. Read the project goal
with `docs_read(id="goal")`. An ID alone returns the full Markdown and its revision.
Find related documents with `docs_read(path="apps/linter/src/docs.rs")` or list those linked
to a manifest with `docs_read(package="apps/linter/Cargo.toml")`. A path matches both
explicit file links and package members.

Browse **Docs → Templates**, call `docs_templates_read()` or run `linter docs templates`.
For one template use `docs_templates_read(id="process")` or `linter docs templates process`.
Follow its starter and required sections. A note covers exactly one file.
Goals, objectives and processes can stand alone. Only linked sources trigger stale reviews.
Except for notes, a document can track one package alongside individual files. The package
tracks Git-visible files, including additions and deletions, excluding ignored files and
nested packages.

Use `docs_save` with the complete body, file list and any package manifest. For an update,
include the revision from the full read. If the document or its sources changed since that
read, read it again and reconcile the changes before saving.

After edits, check `docs_read(stale=true)`. Review each document against its `changed` paths,
correct the text and links, then save and check again. Any stale document blocks completion
of a full workflow.

## By hand

```sh
curl -fsSL https://github.com/opentyped/linter/releases/latest/download/install.sh | sh
```

Two binaries ship together. `linter` provides the CLI and web UI. `mcp` serves tools to agents.

```sh
linter init                 # create arch/arch.db and ignore /arch/ in Git
linter seed                 # install bundled definitions and templates
linter workflow start start_new   # use start_existing for a project with source
```

Follow the interview and approve the proposed rules before applying them. Once the spec is locked:

```sh
linter check                # ends with 1 when something is not as it says
linter accept               # keep what is wrong today: later checks tell what is new
linter describe arch.spec   # how a spec is written; or any rule or language of `linter catalog`
linter add nesting          # have the spec name it
linter fmt                  # the spec in its one form: in order, with its comments
linter ui                   # files, what they use and what is wrong, as a page
```

`linter search` works without a spec. Use `linter search notes` to read existing code notes.

```sh
linter search init
linter search explore "how are payments retried"
linter search impact Wallet
linter search affected src/wallet.ts
linter search notes src
```

In GitHub Actions: `- uses: opentyped/linter@v0.1.3`

## Workflows

Use `start_new` for an empty project, `start_existing` for adoption, `design` for features or fixes,
and `refactor` to preserve behavior. `feature` starts `design`. The default mode is `full`.
Use `plan` for a proposal or `review` for a read-only refactor assessment.

```text
linter workflow list
linter workflow start NAME [REQUEST] [--mode review|plan|full]
linter workflow feature REQUEST
linter workflow status [RUN]
linter workflow mark RUN POSITION STATUS [NOTE]
linter workflow approve RUN POSITION
linter workflow apply RUN
```

`status` defaults to the latest run. Mark only the current one-based position. Use `active` to
claim it or give a note with evidence for `done`, a reason for `skipped` or a blocker for `blocked`.
Only a person can approve the exact setup proposal in the UI or with `approve`. At
`change/specification`, `apply` writes and locks that proposal. See the
[workflow guide](domain/workflows/workflow/guide.md) for MCP tools and execution rules.

## Local state

`linter init` adds `/arch/` to the project’s `.gitignore`. Git keeps tracking previously committed files.
Back up `arch/arch.spec` and the local SQLite database `arch/arch.db`
before cleaning or moving a checkout. Rebuilding the index cannot recover documents, workflow edits,
runs, locks or accepted findings. Each missing lock or acceptance record falls back to its
legacy file (`arch/arch.lock` or `arch/arch.accepted`). New writes go to the database.

### Seed a project

Run `linter init` and then `linter seed` in the project directory. Both work offline in an empty
directory. Use `-C PATH` to select another project. Seeding installs the bundled skills, tasks,
workflows and document templates. Rerunning `init` leaves existing data intact.
**Rerunning `seed` replaces skills and tasks with matching bundled IDs.** Use a new ID for local
variants. Existing workflows, templates, documents and run snapshots keep their saved contents.
Only the setup workflow’s apply step writes the approved spec.

New projects start with zero documents. Use `linter docs templates` to list templates or
`linter docs templates goal` to see the required sections. After agreeing on a goal, save it with
`linter docs save goal --template goal < goal.md`. File and package links are optional for goals.

Use `linter docs read goal` for the current goal and `linter docs read --stale` for pending reviews.

## A rule of your own

```rust
//! `short`: no function is longer than this.
//!
//! ```kdl
//! short max=20
//! ```

use sdk::{Setting, Kind, Project, Result};

fn arch_check(setting: &Setting, project: &Project) -> Result {
    let max: u32 = setting.property("max")?;
    let mut found = Vec::new();
    for file in project.code() {
        let functions = file.declarations().into_iter().filter(|it| it.kind == Kind::Function);
        let long = functions.filter(|it| it.lines > max);
        found.extend(long.map(|it| file.finding(it.line, "is too long")));
    }
    Ok(found)
}

sdk::rule!(check);
```

A crate of type `cdylib`, with `sdk = { git = "https://github.com/opentyped/linter", tag = "v0.1.3" }`,
built for `wasm32-wasip2`. A spec names it by its path or URL: `rule "short" "rules/short.wasm"`.
What it starts with is what `linter describe short` says. The [project goal](#project-documents) has the principles.
