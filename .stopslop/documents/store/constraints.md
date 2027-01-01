---
template: requirements
directory: '.'
dependencies:
  files:
  - schema.sql
reviewed:
  schema.sql: e399f0eac1267fdf
---
# When a reference survives deletion

## What it is given

The local SQLite database holds workflow_run for a run, code_file for indexed files and code_fingerprint for the state at which they were indexed.

## What it gives back

Deleting a run removes its stages, assignments, task instructions, attempts and output records. It leaves activity in the log. Rebuilding the code index can change a declaration ID.

## Rules

In workflow_instruction, assignment_id and position form the primary key. Positions start at 1. Each row requires the Markdown for that task.

The unique workflow_stage_coordinator index permits one lead review per stage. A new stage with one group has none. Parallel groups share one. workflow_submission.verdict records passed, rejected or blocked. Only a passing attempt can publish an output.

A unique file path identifies one code_file. The parent of a code_declaration is optional. A code_reference can keep the calling declaration even when the target is unresolved. The text column of code_fingerprint identifies the inputs of the current code index.

A stage position is unique within a run, an assignment name within a stage and an output name within a submission. The integrated count and output size cannot be negative. Assignment roles are group and coordinator. A saved instruction is unique by assignment and positive task position.

SQLite validates the run definition and verification JSON. Log fields must be a JSON object and vector origins a JSON array. A digest in embedding takes 32 bytes and a vector takes 1,024.

Explicit indexes cover submission attempts by assignment and task, activity by target, level, run and assignment, declarations by name, file and parent, references by caller and target, and mentions by name and caller.

SQLite enforces these foreign keys.

- workflow_stage.run_id references workflow_run.id with ON DELETE CASCADE.
- workflow_assignment.stage_id references workflow_stage.id with ON DELETE CASCADE.
- workflow_instruction.assignment_id references workflow_assignment.id with ON DELETE CASCADE.
- workflow_submission.assignment_id references workflow_assignment.id with ON DELETE CASCADE.
- workflow_output.submission_id references workflow_submission.id with ON DELETE CASCADE.
- code_declaration.file references code_file.id.
- code_declaration.parent references code_declaration.id.
- code_reference.by references code_declaration.id.
- code_reference.declaration references code_declaration.id.
- code_reference.file references code_file.id.
- code_mention.by references code_declaration.id.

The application also matches values without foreign keys.

- Rust joins code_declaration.digest to embedding.digest for ranking. A digest can exist without a cached vector.
- Rust uses code_declaration.id as the implicit code_posting.rowid for full-text search.
- code_declaration.owner identifies a resolved type by code_declaration.id. The parent records syntactic nesting. The subtree_end value bounds a range of IDs.
- Matching code_mention.name to code_declaration.name finds possible callers. Names alone cannot establish a resolved call.
- For a comparison, the main agent records the chosen group in workflow_assignment.selected on the review assignment. The name must belong to the same stage.
- log.run_id can correlate an event with workflow_run.id even after the run is removed.
- log.assignment_id can correlate an event with workflow_assignment.id without requiring a matching row.

Two links live inside JSON. A restarted run can record its predecessor in workflow_run.definition. A vector origin in embedding.sources can refer to a declaration in one code snapshot.

SQLite maintains sqlite_sequence for log.id and four internal tables for the contentless code_posting search index. The index stores terms and row IDs. Read the original text from its source.

## No requirements

A matching value in a log or a reusable vector can outlive its original record.