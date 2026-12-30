---
template: process
directory: '.'
dependencies:
  files:
  - apps/mcp/src/guide.txt
  - apps/mcp/src/server.rs
  - apps/stopslop/src/cli/search.rs
  - apps/stopslop/src/main.rs
  - apps/stopslop/ui/openapi.json
  - apps/stopslop/vscode/package.json
  - domain/linting/crates/arch/src/checks.rs
  - install.sh
reviewed:
  apps/mcp/src/guide.txt: a29d146a09b3e6b8
  apps/mcp/src/server.rs: 8129cecbc5767792
  apps/stopslop/src/cli/search.rs: 645d7af363cee7ce
  apps/stopslop/src/main.rs: 8f0fde261bdb5e5f
  apps/stopslop/ui/openapi.json: d6971520a4b3fc7f
  apps/stopslop/vscode/package.json: bb5c9b1acd5d1433
  domain/linting/crates/arch/src/checks.rs: 39866dca709737ee
  install.sh: add5319325f8a020
---
# Using Stopslop

## Steps

### Set up a Git checkout

Install the CLI and MCP server on macOS or glibc Linux. Set `STOPSLOP_BIN` first to change the destination.

```sh
curl -fsSL https://github.com/opentyped/stopslop/releases/latest/download/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
stopslop init
stopslop ui
```

`init` creates `.stopslop/`. Built-in workflows, skills, tasks and templates are available immediately. Commit project additions, full overrides, documents, annotations, named graphs and their revisions, the spec and its lock. Only `.stopslop/local/` is disposable. Finish or cancel active assignments before removing local state.

`ui` prints the local URL and reuses a running server. To give an agent project access, start `mcp -C /path/to/checkout` over stdio.

### Agree on the architecture

Choose `start_new` or `start_existing` with the owner. For example, run `stopslop workflow start start_existing` and inspect `stopslop workflow status`. In Workflows, each stage lists its groups and ordered tasks. Select a task to preview its instructions. Expand Outputs to see what carries forward. Claim each ready group for a distinct agent. Start its restricted server with `mcp -C /path/to/checkout --assignment ID`. The delegate reads `workflow_brief` with no arguments. In a shared session, use `assignment` instead of `directory`.

Read the Goal with the owner. To start or revisit it, ask the agent for `purpose/goal`. Each agreed outcome gets one What, How and Why requirement. In **Skills**, choose **Preload** to include a skill in new sessions. Reconnect MCP after changes. Project assignments keep the selection from the start of the run. Blind and report groups receive only the skills named in their tasks. Approve proposals in the UI or with `stopslop workflow approve ASSIGNMENT DIGEST`. Inspect the combined result with `stopslop workflow diff RUN` before `stopslop workflow apply RUN SNAPSHOT`. Applying leaves changes unstaged.

To edit policy directly, add languages and rules, use each rule in its layer, then run `stopslop lock` and `stopslop check`. Commit `.stopslop/stopslop.spec` and `.stopslop/stopslop.lock` together.

### Model a decision

Save your Goal and ask your agent to run the `knowledge` workflow on a decision that could go two ways. In **Design → Knowledge graph**, select a noun or verb to inspect its meaning, quotations and code. Use **Add note** on a concept, relationship or flow step. Ask your agent to read your feedback with `knowledge_notes` and reply on the same item with `knowledge_note`. That returns the note ID. Refresh to see the reply.

In **Flows**, simulate a scenario. Select a step to inspect its branch, state and implementation. Check the real application separately.

Each tab shares one `.stopslop/kg/<graph>.yaml` file across both views. **Copy** starts an independent design. **Save revision** stores an exact snapshot in `.stopslop/kg/<graph>/<revision>.yaml.gz`. Open **Revisions** to inspect or copy a snapshot. **Restore** replaces the working graph, including its notes. Review both versions before confirming.

### Trace a change

- Search with `code_search` or browse signatures with `code_outline`. Send the unchanged target to `code_expand` for source and nearby signatures. For line context try `src/pay.ts:42`, depth zero and `context=8`.
- Follow callers and tests with `code_impact`. Check possible matches at their use sites. Continue with `next` as `offset`.
- `arch_dependencies` shows caller → dependency. Inspect the first divergent layer. Permissions alone cannot prove use.
- Find documents, notes or guidance with `docs_search`, `annotations_search` or `catalog_search`. `stopslop search init` installs one local embedding model for code and project knowledge. Search falls back to text when it is unavailable.

### Review evidence

Read the template, document and revision before editing. `docs_save` replaces the body and links. Resubmit the dependencies you want to keep. `docs_append` adds text to a current document. Submit task evidence separately with `workflow_submit`. Reconcile conflicting edits before retrying.

Location groups documents. **Depends on** invalidates them. A note tracks one file. Other documents may stand alone. Linked folders track visible descendants. Keep guarantees in `<package>/requirements` and entities in `<package>/concepts`. Define each part before its collection.

VS Code uses the nearest folder containing `.stopslop` or `.git`. In a trusted workspace, select code and press Alt+A (⌥A on Mac), or use Explorer on a file or folder. Choose a preset or type feedback. Delete from the hover or editor menu.

`stopslop --json annotations read --group review` lists feedback. Lines are one-based and inclusive. Files and folders omit line numbers. Use `.` for root. Preserve attribution. Get the current note revision before editing or deleting. Recheck a moved target against source and supply the reviewed revision.

## Checks

- Run `stopslop check` and `stopslop gaps`. On unfamiliar projects use `--no-run` to skip external programs. Automatic UI checks skip them too. Unchanged rule inputs can reuse results for one minute. Document checks stay live.
- Open an issue for source context. The activity feed records operation names, timing, outcome and related runs. It can miss events under contention.
- A trailing `stopslop:allow single -- preserves an audit breakpoint` covers its line. Immediately above a construct it covers the construct. `stopslop:allow-file` covers a file. Firm findings require correction.
- Findings and search failures exit 1. Other operation failures exit 2. Use `kind` and `reason` in JSON. Recheck stale links and template violations before finishing a full run.

See `workflow/guide` for delegation and `development` for repository checks.