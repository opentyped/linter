---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/discussion.rs
  - domain/knowledge/crates/knowledge/src/notes.rs
reviewed:
  domain/knowledge/crates/knowledge/src/discussion.rs: eb81c1f85e91054b
  domain/knowledge/crates/knowledge/src/notes.rs: f98156b2a23bd7c2
---
# Discuss one design decision

## What

The owner can question a particular step without changing the claim that other flows use.

## How

The owner adds a note to a concept, relationship or flow step. The agent reads the note and replies on the same target. If an interpretation needs support, the agent looks for a document. A supported relationship cites the document. An unsupported idea stays a proposal.

## Why

A review comment can start an investigation. It cannot turn a suggestion into an agreed requirement.