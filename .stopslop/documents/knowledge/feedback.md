---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/discussion.rs
  - domain/knowledge/crates/knowledge/src/notes.rs
reviewed:
  domain/knowledge/crates/knowledge/src/discussion.rs: 9709f7c77090d34a
  domain/knowledge/crates/knowledge/src/notes.rs: 0b2cbae1183ddf35
---
# Discuss one design decision

## What

The owner can question a particular step without changing the graph node it visits.

## How

The owner adds a note to a concept, relationship or flow step. The agent reads the note and replies on the same target. If an interpretation needs support, the agent looks for a document. A supported relationship cites the document. An unsupported idea stays a proposal.

## Why

A note on a step stays with the flow. A note on a node stays with its graph. A reply is a separate note. An agent can edit its own words and must leave the owner’s note intact.

A review comment can start an investigation. It cannot turn a suggestion into an agreed requirement.