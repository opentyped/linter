---
template: requirements
directory: '.'
dependencies:
  files:
  - schema.sql
reviewed:
  schema.sql: 9d746c021438fdce
---
# What lives in the local database

## What it is given

A checkout supplies code and authored resources. Agents submit evidence during a run. The terminal, MCP server and local UI emit activity events.

## What it gives back

The local database at `.stopslop/local/stopslop.db` separates three kinds of data.

**Find code and context**

- `code_file` records the path, language and test flag of a file. `code_declaration` records each declaration, its file, signature, line range, nesting and owner.
- `code_reference` connects a use site to its target when known. `code_mention` records a possible mention and whether it looks like a call.
- `code_fingerprint` identifies the inputs of the published index. `code_posting` indexes search terms for declarations outside tests.
- `embedding` stores the exact input text, its SHA-256 digest, a 256-dimensional vector and all origins as JSON. Code, documents, annotations and catalog entries can share one vector.

**Inspect a run**

- `workflow_run` stores the request, frozen definition, baseline, status and times. `workflow_stage` stores the stage order, starting point, result snapshot and status.
- `workflow_assignment` identifies a group or coordinator, agent, progress and selection. `workflow_submission` records each attempt, its task position, verdict and verification evidence.
- `workflow_output` points to an accepted output by name, kind, object and size. JSON artifacts live under `.stopslop/local/outputs/`. A patch refers to a Git diff between snapshots.

**Follow activity**

- `log` stores the event time, level, target, optional message, structured fields and optional run and assignment IDs. The activity feed keeps at most 5,000 events. A full queue can drop events.

## Rules

Search can rebuild the code index and vectors. Refresh publishes related rows together. Declaration IDs belong to one snapshot. A design link identifies a path and optionally a qualified declaration. It survives rebuilding the index.

One run contains stages. Each stage has assignments. Each assignment receives submissions. A passing submission can publish outputs. Forgetting a closed run removes its stages, assignments, submissions and output records. Log entries can outlive the run.

## No requirements

Git holds project documents, annotations, graphs, custom definitions and approved policy. Removing the local database loses run history and logs. A fresh index cannot reconstruct them. Keep active work until it is applied or cancelled.