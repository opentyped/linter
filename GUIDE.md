# Linter guide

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
`linter search init` adds embedding matches. If a model file disappears, the next search uses words
and code structure. Restore the model with `linter search init`. The running server picks it up
on the next search.

Skills owns lessons and groups. Workflows owns tasks, workflow definitions and runs.
Use `catalog_read` before `catalog_save` to edit definitions for future runs.
MCP has no delete tool or legacy aliases. CLI names are unchanged.

### Recovering from failed operations

HTTP returns JSON on API errors. MCP sets `isError` and returns the same object in
`structuredContent` and as JSON text. With `linter --json`, operation failures go to stderr.
Lint findings and empty searches are successful operations.

```json
{"kind":"aborted","message":"outdated revision, read the document again","reason":"stale_revision","details":{"metadata":{"id":"api/auth"}}}
```

Every error requires `kind` and `message`. Both `reason` and `details` are optional.
HTTP 400 `invalid_argument` means correct the input. HTTP 409 can mean `already_exists` (choose another ID) or `aborted` (inspect current state before retrying).
HTTP 422 means `failed_precondition` (satisfy the prerequisite first).
Use `details.fields` for input errors. Each entry has a `field` path and a `message`.
For a type mismatch, look for the top-level field and its declared type. For example,
`docs_read` reports `stale` with `expected boolean or null` if given a string.
For array items, the field includes the zero-based index, such as `files[1]`.
The UI shows the public message and each distinct field correction. A rejected document save keeps the draft.
Values in `details.metadata` are strings. Private causes stay on the server.

| `reason` | HTTP and kind | Recovery |
| --- | --- | --- |
| `package_reader` | 422 `failed_precondition` | Restore the package reader for `details.metadata.language` and retry the query. |
| `empty_history` | 404 `not_found` | No runs exist. Choose a workflow before calling `workflow_start`. |
| `missing_run` | 404 `not_found` | Check `details.metadata.run` and the project directory. If `latest` is present, inspect that run with `workflow_status` before deciding which run to use. |
| `stale_position` | 409 `aborted` | Read `workflow_status` for `details.metadata.run` and review `details.metadata.expected`. |
| `already_active` | 409 `aborted` | Read `workflow_status` for `details.metadata.run` before continuing the active step. |
| `run_complete` | 422 `failed_precondition` | Inspect the final checklist for `details.metadata.run`. Further marks are rejected. |
| `stale_revision` | 409 `aborted` | Reload `details.metadata.id` with `docs_read` and reconcile edits before saving. |
| `missing_file` | 404 `not_found` | Restore `details.metadata.path` or replace the indicated `files[index]` link. Indices follow the submitted order. |
| `missing_package` | 404 `not_found` | Replace `details.metadata.path` with a manifest listed by `docs_read`, or unlink the package. |
| `stale_document` | 422 `failed_precondition` | Review the changed files for `details.metadata.id`, update the document and retry completion. |

For the three workflow conflicts, Runs and Tools refresh the selected run.
The rejected note stays under **Unsaved note** with its original run and step.
Copy it before leaving the page or dismissing the notice. The UI never resubmits
the mark or transfers the note to another assignment.

Saving an existing document without its revision returns `already_exists`
with reason `missing_revision`. Passing a revision for a new document returns
`failed_precondition` with reason `unexpected_revision`. If the linked files change
and the text stays the same, saving returns `failed_precondition` with reason
`uncorrected_document`. Each identifies the document in `details.metadata.id`.

Trying to approve through MCP returns `permission_denied`. A person must
approve through the local UI or CLI. The local UI server trusts local requests and performs
no identity check. Keep it on loopback.

Search exits with 1 on failure. Other operation failures exit with 2. A completed check
with findings exits with 1. Unexpected internal failures have a generic public message.
See `/openapi.json` for HTTP status mappings.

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
`linter docs save` reads UTF-8 Markdown from standard input. The template's `max_chars`
counts Unicode scalar values, including line breaks. Invalid input leaves the saved revision intact.
Redirecting `linter docs read goal > goal.md` preserves the stored Markdown exactly, including
trailing spaces and line endings. Redirected `docs save` output follows the same rule.
The browser editor preserves existing line endings. New lines use the first line ending in the
loaded Markdown, or LF when it has none.

A note covers exactly one file. For structured templates, start with the title and fill
each required section in order. Fenced code counts as content. Fence markers alone
leave a section empty, and headings inside code never start sections.
Goals, objectives and processes can stand alone. Only linked sources trigger stale reviews.
Except for notes, a document can track one package alongside individual files. The package
tracks Git-visible files, including additions and deletions, excluding ignored files and
nested packages.

Use `docs_save` with the complete body, file list and any package manifest. For an update,
include the revision from the full read. If the document or its sources changed since that
read, read it again and reconcile the changes before saving.

In **Docs**, a stale revision opens a comparison with the latest saved version.
**Keep editing my draft** retains your text and links. Review them and click
**Save document** to replace the compared version. **Discard draft** asks for
confirmation before loading the saved version. Neither choice writes automatically.

After edits, check `docs_read(stale=true)`. Review each document against its `changed` paths,
correct the text and links, then save and check again. Any stale document blocks completion
of a full workflow.

## By hand

```sh
curl -fsSL https://github.com/opentyped/linter/releases/latest/download/install.sh | sh
```

Two binaries ship together. `linter` provides the CLI and web UI. `mcp` serves tools to agents.

Run these commands from your project root. Code search and linting use Git to list files.
For a new project, run `git init` first. You can search before your first commit.

```sh
linter init                 # create arch/arch.db and ignore /arch/ in Git
linter seed                 # install bundled definitions and templates
```

Run `linter ui` and open the printed address. If port 4600 is busy, run `linter ui --port 0`
to use a free port. Choose **Existing project** or **New project**,
describe the goal in **Run request**, and select **Start run**. If setup is already underway,
**Resume setup** opens that interview. Bookmark the run URL to return to it directly.

For terminal setup, run `linter workflow start start_existing` for existing code or
`linter workflow start start_new` for an empty project.

If setup is interrupted, run `linter check`. When the spec is missing, it shows the next setup command
or the run number to resume with `linter workflow status <run>`. This check leaves the project unchanged.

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

In GitHub Actions: `- uses: opentyped/linter@v0.2.1`

### Building the CLI and MCP server

Run `cargo apps` when switching between development and integration tests. It builds
`target/debug/linter`, `target/debug/mcp` and the three `run` test executables without running them.
Including the integration tests keeps the WebAssembly dependency features aligned with
`cargo test --workspace --locked`. A binaries-only build is cheaper for a clean checkout
if you won’t run tests.

For a native release build on a machine with spare cores, run
`cargo build --locked --release -p linter -p mcp -j 10 --timings`. The repository defaults to
four jobs to limit memory during development. Cargo writes the timing report under `target/cargo-timings/`.

GitHub builds the native binaries, language definitions and WASM modules on `main`. Wait for
both CI and the release workflow to pass before tagging that commit. If artifacts expire, rerun
the main build before retrying the tag. A release becomes latest after clean installs pass.

### Running architecture tests

The native binaries share one Wasmtime engine configuration. Grammars use core WASM.
Rules and package readers use components with WASI Preview 2. Keep both runtime versions
in sync in `Cargo.toml`. Guest profiling and interactive debugging are disabled.

For repeated tests, keep `--workspace` and filter by test name, for example
`cargo test --workspace --locked review_requires_the_latest_document`.
Switching the selected packages can change dependency features and rebuild Wasmtime.

Build the WASM modules with `cargo modules --locked` before running
`cargo test --workspace --locked`. The `arch` crate links one integration runner.
Use `cargo test --workspace --locked --test run rules::` for rule examples or replace `rules::`
with a suite such as `manifests::`. Register each new sibling module in
`domain/linting/crates/arch/tests/run.rs`.

The linter CLI and UI integration suites share `apps/linter/tests/run.rs`.
Register new modules there under `tests/run/`. Use
`cargo test --workspace --locked --test run workflow::` to filter the workflow suite.
The other linter suites use `check::`, `search::` and `seed::`.

### Exploring layers

Drag to pan the map. Scroll or pinch to zoom. Hover over a file for its path and dependency counts.
Select it to trace its dependencies and consumers. The map uses Canvas 2D and does not require WebGL.

### Refreshing the UI

Returning to a page waits for a fresh map and issue report when those reads were inactive.
The UI cancels superseded reads and ignores late responses. Loaded tool and template definitions
stay cached while their view is mounted. Refresh preserves the tool filter
and a document draft’s undo history. Replacing the text with a different version resets undo.

In **Tools**, refreshing a workflow keeps the selected run number. If it disappears, choose another
run or refresh after restoring it. Only **Latest run** asks for status without a run number.

In **Workflows** and **Tools → workflow_mark**, unsent notes and proposals survive a run refresh
or a switch to another run and back. If the step or its saved evidence changes, expand **Unsaved note**
to copy the earlier text. Leaving the page, switching tools or reloading the browser drops drafts.

The UI uses React Router hash links. Selecting a document, layer or workflow replaces the
current history entry so Back returns to the previous page. Run `npm --prefix apps/linter/ui run format`
to apply Prettier and `npm --prefix apps/linter/ui run check` to verify the UI.

### Local HTTP API

`linter ui` serves its contract at `/openapi.json`. Each resource in
`apps/linter/src/page/api/routes/` defines its Axum handlers and utoipa operations together.
Merge its router in `routes.rs`. For project operations, return `Reply<T>` with the same success
type as the OpenAPI response. `json(state, operation)` runs the operation and encodes its result
on one blocking worker. The worker retains exclusive project access until it finishes, even if
the client disconnects.

In `arch.spec`, `rest path="…" reply="Reply"` requires each annotated `Reply<T>` handler
to document a 2xx body. Every declared success must match `T` by final type name,
list depth and optionality. For example, document `Reply<Vec<User>>` as `[User]`.
Aliases compare by name. Other return types get naming checks only.

`POST /api/selections` accepts exactly one code query, for example
`{"code_search":{"query":"charge","limit":5}}`. The response groups matches under `files`.
Copy a target into `{"code_expand":{"targets":["bank.py:4"]}}` for source and dependency
signatures. Use `code_outline` for declarations and `code_impact` for consumers. To continue
a page, repeat the same query with its returned `next` as `offset`.

`GET /api/docs` lists summaries and package manifests. `GET /api/templates` lists the project's
document templates. Read Markdown and its revision with `GET /api/docs/{id}`. Encode slashes in
grouped IDs, for example `/api/docs/sdk%2Fconcepts`.

`PUT /api/docs/{id}` accepts the complete `docs_save` input, including the matching ID. Omit
`revision` on creation. If the document or its linked files change after a read, the server
rejects the outdated revision with HTTP 409. Compare the current Markdown and changed files
before saving a corrected draft with the new revision.

`PUT /api/catalog/{kind}/{id}` creates or replaces a skill, task or workflow. Send the complete
definition as the body. For example, `PUT /api/catalog/skill/testing%2Fexample` accepts
`{"id":"testing/example","body":"# Check the result"}`. The path must match the definition.
A missing reference rejects the entire change. Existing runs keep their frozen definitions.
MCP clients use `catalog_save` with the same definition under `item`.

`GET /api/catalog` returns current skills, tasks and workflows. Clients that previously
read `catalog.runs` should use `GET /api/runs` for summaries, newest first. Each entry
has `id`, `name` and the first unfinished task’s `status`, or `complete`.
`GET /api/runs/{id}` returns the saved request, checklist, notes and frozen instructions.
A malformed or nonpositive ID returns 400. A missing run returns 404.

The first history request on an older project builds missing summaries in
`arch/arch.db`. This requires write access and leaves frozen runs and catalog entries
unchanged. Later requests read the summaries. An older client can still mark a task.
The next history request rebuilds just that run’s summary. No reseeding is needed.

Export the contract from the repository root after a change.

```sh
npm --prefix apps/linter/ui ci
npm --prefix apps/linter/ui run contract
npm --prefix apps/linter/ui run build
```

The contract command builds the CLI, validates its output and generates the client before replacing
`openapi.json`. Regular UI builds use the checked-in JSON without invoking Cargo.
Commit the JSON with the Rust change. The workspace tests compare it with a fresh export. The UI build
generates TypeScript types and a runtime lookup from `x-error-statuses`. Change the mapping
in Rust’s `Kind::http_status` and refresh the export. If the error body is unusable, the UI
infers a kind only for a status with one possible kind. Rebuild the Rust binary to embed the updated UI.

## Workflows

Use `start_new` for an empty project, `start_existing` for adoption, `design` for features or fixes,
and `refactor` to preserve behavior. `feature` starts `design`. The default mode is `full`.
Use `plan` for a proposal or `review` for a read-only refactor assessment.

```text
linter workflow list
linter workflow start NAME [REQUEST] [--mode review|plan|full]
linter workflow feature REQUEST
linter workflow status [RUN]  # omit RUN for the latest, supply a positive ID for a specific run
linter workflow mark RUN POSITION STATUS [NOTE]
linter workflow approve RUN POSITION
linter workflow apply RUN
```

`status` defaults to the latest run. Mark only the current one-based position. Use `active` to
claim it or give a note with evidence for `done`, a reason for `skipped` or a blocker for `blocked`.
The CLI lists the available marks. In MCP, use `next.statuses` for ordinary tasks. At approval,
`next` gives the human confirmation command and `marks` lists the remaining agent actions.
HTTP run responses include `marks` for the current task. The server validates notes and checks
project files at the relevant workflow steps. Even in a custom workflow, `design/approval`
allows agents to block or claim the step, never to skip or complete it. The local UI records
the person's note. The CLI records confirmation after the person types `approve`.

With `--json`, `workflow approve` shows the proposal and prompt on stderr, which must be a
terminal. Redirect stdout to capture the updated run as JSON. If stderr is redirected,
approval stops before reading input. Run without `--json` to review on stdout.

Only a person can approve the exact setup proposal in the UI or with `approve`. At
`change/specification`, `apply` writes and locks that proposal. See the
[workflow guide](domain/workflows/workflow/guide.md) for MCP tools and execution rules.

## Local state

`linter init` adds `/arch/` to the project’s `.gitignore`. Git keeps tracking previously committed files.
If the new rule would hide unrelated files in `arch/`, initialization stops before changing the ignore
file or creating the database. Move those files first, or add `/arch/` yourself if the entire directory
should stay local.
Back up `arch/arch.spec` and the local SQLite database `arch/arch.db`
before cleaning or moving a checkout. Rebuilding the index cannot recover documents, workflow edits,
runs, locks or accepted findings. Each missing lock or acceptance record falls back to its
legacy file (`arch/arch.lock` or `arch/arch.accepted`). New writes go to the database.

### Seed a project

The build embeds defaults from `domain/workflows/workflow/` (skill Markdown, task YAML and
top-level workflow YAML). Rebuild the binary after editing them. The UI, CLI and MCP read
the project's live definitions from `arch/arch.db`. Starting a run copies the tasks and
skills into its checklist. Later edits affect future runs.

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

Use the SDK in this checkout or pin `tag = "v0.2.1"` for the same `&Context` callback.

Build a Rust `cdylib` for `wasm32-wasip2` with a path dependency on
`domain/linting/crates/sdk` in this checkout. Each configured rule receives one
`&Context`. Read settings through `ctx.setting`, select files from `ctx.area` and
query code through `ctx.repository`. The host checks permissions for `ctx.programs.run`.

```rust
//! `short`: limit function length.
//!
//! ```kdl
//! short max=20
//! ```

use sdk::{Context, Finding, Verdict, declaration::Kind};

fn check(ctx: &Context) -> Verdict {
    let max: u32 = ctx.setting.property("max")?;
    let mut found = Vec::new();
    for path in &ctx.area.sources {
        for item in ctx.repository.code(path).declarations() {
            if item.symbol.kind == Kind::Function && item.span.lines > max {
                found.push(Finding::at(path, item.span.first, "function is too long"));
            }
        }
    }
    Ok(found)
}

sdk::rule!(check);
```

Register the module with `rule "short" "rules/short.wasm"` in `arch/arch.spec` and
add `short max=20`. Run `linter describe short` to read its opening documentation.

Tool rules declare allowed commands in the spec, for example
`rule "rustfmt" "rules/rustfmt.wasm" { run "cargo fmt" }`.
A denied command returns a refusal. A completed command returns a `Run` even on a
nonzero exit. Check `run.failed()` and resolve reported paths with `run.locate(path)`.

When migrating a four-argument Rust callback, keep `sdk::rule!(check)` and take
`ctx: &Context`. To reuse existing local names, write
`let Context { setting, area, repository, .. } = ctx;`. Existing compiled rules
still use the same WASM contract.
