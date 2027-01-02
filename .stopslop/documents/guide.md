---
template: process
directory: '.'
dependencies:
  files:
  - apps/mcp/src/guide.txt
  - apps/mcp/src/reply.rs
  - apps/mcp/src/server.rs
  - apps/stopslop/src/api/routes/run/instructions.rs
  - apps/stopslop/src/cli/search.rs
  - apps/stopslop/src/main.rs
  - apps/stopslop/ui/openapi.json
  - apps/stopslop/ui/src/_components/studio/runs.tsx
  - apps/stopslop/vscode/package.json
  - domain/linting/crates/arch/src/checks.rs
  - install.sh
reviewed:
  apps/mcp/src/guide.txt: 987b5c427e4ab889
  apps/mcp/src/reply.rs: e28780f6ac255e34
  apps/mcp/src/server.rs: addd45e8eba5450a
  apps/stopslop/src/api/routes/run/instructions.rs: 367a5831603fd385
  apps/stopslop/src/cli/search.rs: db8d7f7a2ccdb017
  apps/stopslop/src/main.rs: 8f0fde261bdb5e5f
  apps/stopslop/ui/openapi.json: 2a8167786cbaca40
  apps/stopslop/ui/src/_components/studio/runs.tsx: 1d0152c2ee0df3b3
  apps/stopslop/vscode/package.json: bb5c9b1acd5d1433
  domain/linting/crates/arch/src/checks.rs: 2d05b5a7bf0881c8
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

`init` creates `.stopslop/`. Built-in workflows, skills, tasks and templates ship with the binary. Open **Workflows** to preview a task. Its review options come from the installed catalog. Commit project additions, full overrides, documents, annotations, project ontologies, graphs, saved revisions, flows, the spec and its lock. Only `.stopslop/local/` is disposable. Finish or cancel active assignments before removing local state.

`ui` prints the local URL and reuses a running server. To give an agent project access, start `mcp -C /path/to/checkout` over stdio.

### Agree on the architecture

In **Workflows**, preview tasks and expand Outputs to see what passes between stages. Ask your agent to run `start_new` for an empty project or `start_existing` for existing code. The agent starts the chosen workflow through MCP and assigns one agent per ready group. One group advances automatically. The main agent reviews parallel groups together. In **Runs**, open the current task or expand **Other stages** to see earlier work and upcoming steps.

**Agent instructions** shows the Markdown sent to the agent. **Copy Markdown** copies the displayed message. A **Task preview** shows the definition and expected outputs when no message was recorded. Open a task to read its Markdown answer, recorded instructions and check results. A compliance task shows the agent’s summary separately from the automated check. **Run diff** shows the patch and **Files** lists changed paths. **Run details** holds the ID, baseline and cancellation action.

For a delegate, claim the group first. Start its restricted server with `mcp -C /path/to/checkout --assignment ID`. Call `workflow_brief` without arguments. Use the main session for `ui_start`. In a shared session, use `assignment` instead of `directory`.

Read the Goal with the owner. To start or revisit it, ask the agent for `purpose/goal`. Each agreed outcome gets one What, How and Why requirement. In a new MCP project session, read `preload/main`. In **Skills**, choose **Preload** to include a skill in project assignments when a run starts. Blind and report groups receive only the skills named in their tasks. Approve proposals in the UI or with `stopslop workflow approve ASSIGNMENT DIGEST`. Inspect the combined result with `stopslop workflow diff RUN` before `stopslop workflow apply RUN SNAPSHOT`. Applying leaves changes unstaged.

To edit policy directly, add languages and rules, use each rule in its layer, then run `stopslop lock` and `stopslop check`. Commit `.stopslop/stopslop.spec` and `.stopslop/stopslop.lock` together.

### Model a decision

Ask your agent to run `knowledge` with the Goal and one question. For example, what survives deleting a workflow run?

1. In **Design → Ontology**, open Database. Compare foreign keys with application joins. Agents can inspect the vocabulary with `ontology_read` or define a project vocabulary with `ontology_save`.
2. In **Knowledge graph**, create a named graph for that question. Each tab is one graph with one ontology. Select a node for its properties and code, or a relationship for its evidence. Use **Containers** to group related entities. A shared table can stay outside every group. Agents manage graphs with `knowledge_manage` and update facts and containers with `knowledge_save`.
3. Use `knowledge_link` to attach a model by declaration or a table by its first and last SQL lines. Start the range on a unique line such as `CREATE TABLE IF NOT EXISTS workflow_run (`. Use **Add note** to question a specific item. Agents read feedback with `knowledge_notes` and reply with `knowledge_note`.
4. Save an independent process with `flows_save`. Each step names its graph and entity. A single process may visit several graphs. Open **Flow** to try a scenario and follow the steps back to their nodes. Compare the simulated result with actual behavior.

Project ontologies live in `.stopslop/ontologies/`, graphs in `.stopslop/kg/` and flows in `.stopslop/flows/`. Each has its own YAML file. **Copy** duplicates one graph. **Save revision** preserves that graph with its current ontology in `.stopslop/kg/<graph>/<revision>.yaml.gz`. Review both versions before restoring a working graph.

### Trace a change

- Search with `code_search` or browse signatures with `code_outline`. Send the unchanged target to `code_expand` for source and resolved uses. Increase `depth` to follow resolved dependencies. For nearby declarations and possible name matches, repeat with `details=true` and the suggested offset. A matching name alone cannot prove a call. For line context try `src/pay.ts:42`, depth zero and `context=8`.
- Follow callers and tests with `code_impact`. Check possible matches at their use sites. When MCP gives an offset, repeat the call with that offset and the original arguments.
- `arch_overview` with a path shows rules for that file. Add `details=true` for rules that apply everywhere. Use `arch_check(exceptions=true)` to see the findings the project allows.
- `arch_dependencies` shows caller → dependency. Inspect the first divergent layer. Permissions alone cannot prove use.
- Find documents, notes or guidance with `docs_search`, `annotations_search` or `catalog_search`. `stopslop search init` installs one local embedding model for code and project knowledge. Search falls back to text when it is unavailable.
- Before a task, read its assigned skills. With project access, use `catalog_search` with `{"tag":"database"}` to list matching skills or add `"query":"save an order and queue a job together"` to rank just those skills. Open a match with `catalog_read` and `{"kind":"skill","id":"storage/jobs"}`. In **Skills**, choose **Filter by tag** and use **By intent** to rank a search. The editor offers the same fixed domains. Write narrower terms such as “row lock” in the lesson.

### Review evidence

Read the template, document and revision before editing. `docs_save` replaces the body and links. Resubmit the dependencies you want to keep. `docs_append` adds text to a current document. Submit task evidence separately with `workflow_submit`. Reconcile conflicting edits before retrying.

Location groups documents. **Depends on** invalidates them. A note tracks one file. Other documents may stand alone. Linked folders track visible descendants. Keep guarantees in `<package>/requirements` and entities in `<package>/concepts`. Define each part before its collection.

VS Code uses the nearest folder containing `.stopslop` or `.git`. In a trusted workspace, select code and press Alt+A (⌥A on Mac), or use Explorer on a file or folder. Choose a preset or type feedback. Delete from the hover or editor menu.

`stopslop --json annotations read --group review` lists feedback. If `next` is present, repeat the same filters with `--offset` set to that value. Restart at the first page after edits. Lines are one-based and inclusive. Files and folders omit line numbers. Use `.` for root. Preserve attribution. Get the current note revision before editing or deleting. Recheck a moved target against source and supply the reviewed revision.

## Checks

- Run `stopslop check` and `stopslop gaps`. On unfamiliar projects use `--no-run` to skip external programs. Automatic UI checks skip them too. Explicit checks rerun the rules. Automatic checks can reuse a report less than a minute old when the files, spec and modules still match. They always recheck the lock, documents and formatting.
- Open an issue for source context. The activity feed records operation names, timing, outcome and related runs. It can miss events under contention.
- A trailing `stopslop:allow single -- preserves an audit breakpoint` covers its line. Immediately above a construct it covers the construct. `stopslop:allow-file` covers a file. Firm findings require correction.
- Findings and search failures exit 1. Other operation failures exit 2. MCP reports tool errors in text. For CLI JSON, check the error `kind` first. Use `reason` when present. See [HTTP error details](#/docs/documents/code/http-contract) for validation fields. Recheck stale links and template violations before finishing a full run.

See `workflow/guide` for delegation and `development` for repository checks.