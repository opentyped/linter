---
template: requirements
directory: '.'
dependencies:
  files:
  - schema.sql
reviewed:
  schema.sql: e399f0eac1267fdf
---
# What lives in the local database

## What it is given

A checkout supplies code and authored resources. Agents submit evidence during a run. The terminal, MCP server and local UI emit activity events.

## What it gives back

The local database at `.stopslop/local/stopslop.db` separates three kinds of data.

**Inspect a run**

- `workflow_run` stores one request, its frozen definition, baseline, status and times. Rust builds a `Run` from its header and ordered stages.
- `workflow_stage` stores a stage’s position within a run, name, starting point, result snapshot and status. `StageState` adds the assignments.
- `workflow_assignment` records a group or lead review, agent, progress and selection. `Assignment` includes its saved checkpoint.
- `workflow_instruction` preserves the Markdown returned to a delegate by assignment and task position. A later claim can update that position. A preview never overwrites it.
- `workflow_submission` records one attempt, its task position, time, verdict and verification JSON. `Submission` includes its accepted outputs.
- `workflow_output` points to an accepted `Artifact` by name, kind, object and size. JSON artifacts live under `.stopslop/local/outputs/`. A patch refers to a Git diff between snapshots.

**Follow activity**

- `log` stores an `Entry` with an event time, level, target, optional message, structured fields and optional run and assignment IDs. The activity feed keeps at most 5,000 events. A full queue can drop events.

**Find code and context**

- `code_file` records the unique path, language and test flag of an indexed `File`.
- `code_declaration` records a `Declaration` with its file, name, signature, line range, nesting, type owner and optional search digest.
- `code_reference` connects a use site to its target when known. A `Reference` can identify a declaration, a file or an external dependency.
- `code_mention` records a possible mention and whether it looks like a call. A `Mention` locates the enclosing declaration and line.
- `code_fingerprint` records the inputs that produced the current code index. `Fingerprint` compares these inputs before reusing it.
- `code_posting` indexes search terms for declarations outside tests. The full-text index uses the declaration ID as its implicit row ID.
- `embedding` stores the exact input text, its SHA-256 digest, a 256-dimensional vector and all origins as JSON. Code, documents, annotations and catalog entries can share one vector. A ranked `Member` exposes the digest, text and origins.

## Rules

Search can rebuild the code index and vectors. Refresh publishes related rows together. Declaration IDs belong to one snapshot. A design link identifies a path and optionally a qualified declaration. It survives rebuilding the index.

One run contains stages. Each stage has assignments. Each assignment receives submissions. A passing submission can publish outputs. Forgetting a closed run removes its stages, assignments, submissions and output records. Log entries can outlive the run.

## No requirements

Git holds project documents, annotations, graphs, custom definitions and approved policy. Removing the local database loses run history and logs. A fresh index cannot reconstruct them. Keep active work until it is applied or cancelled.