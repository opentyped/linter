---
template: requirements
directory: domain/knowledge/crates/knowledge
dependencies:
  directories:
  - domain/knowledge/crates/knowledge
reviewed:
  domain/knowledge/crates/knowledge: 30cfdaec14ad69e8
---
# Trace design decisions to source

## What it is given

A project checkout, a design question or a change against the last read revision. Supply exact document quotations for requirements and procedures. Identify code by its project path and optionally a qualified declaration.

## What it gives back

The knowledge graph, its open questions, projected relationships, related procedures and live code references. A compact inventory links each statement to its source documents. Follow an ID for conditions and implementation, or start with a file or declaration. An edit returns the new revision and affected IDs. A note keeps its ID through edits, and deletion returns that ID.

## Rules

Keep each graph and its flows, notes and implementation links in `.stopslop/kg/<graph>.yaml`. A copy starts independent of the original. Each named revision preserves the exact YAML in a read-only gzip file. Before restoring, verify both the reviewed snapshot and the working copy. A changed file on either side cancels the restore.

Attach a note to one concept, assertion or flow step. Preserve that identity when grouping claims. Reject a different operation under a step that still has notes or implementation links. An agent may reply and edit its own notes. Only the user may change or remove their feedback. A note supplies no evidence for a claim.

Publish a complete valid edit or leave the previous version intact. Reject an outdated revision, an ambiguous quote or a dangling reference. A simulation must match the revision shown to its caller. Replacing one occurrence leaves identical wording elsewhere intact.

Check document text and implementation independently. A change to procedure wording blocks simulation even when each action still has support. When a declaration moves within a file, find it by identity and content. Expose changed, missing, ambiguous or unavailable source without moving the link to another operation.

## No requirements

The agent and the owner choose the interpretation. The caller chooses whether to apply a workflow result. Source links alone establish no business requirement.