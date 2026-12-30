---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/references.rs
  - domain/knowledge/crates/knowledge/src/syntax.rs
reviewed:
  domain/knowledge/crates/knowledge/src/references.rs: 6f314930f22dfe79
  domain/knowledge/crates/knowledge/src/syntax.rs: 3daa179a0205a700
---
# Trace a decision to a declaration

## What

A developer needs to see which code still implements a design decision.

## How

The agent reads the Goal. The agent selects a relationship. Stopslop finds its code references. For a uniquely identified declaration, Stopslop compares the current code with the reviewed code. If they match, Stopslop reports the current line. Otherwise Stopslop flags the change for review.

An ambiguous name needs a qualified declaration or its starting line. A missing declaration stays visible for review.

## Why

The Goal asks agents to explain what a change must preserve. A line number alone can lead them to unrelated code after an edit.