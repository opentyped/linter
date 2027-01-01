---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/link.rs
  - domain/knowledge/crates/knowledge/src/references.rs
  - domain/knowledge/crates/knowledge/src/references/anchor.rs
  - domain/knowledge/crates/knowledge/src/references/range.rs
  - domain/knowledge/crates/knowledge/src/syntax.rs
reviewed:
  domain/knowledge/crates/knowledge/src/link.rs: 891b72965d653004
  domain/knowledge/crates/knowledge/src/references.rs: acc9dac44742535d
  domain/knowledge/crates/knowledge/src/references/anchor.rs: 69c181f4be9c536c
  domain/knowledge/crates/knowledge/src/references/range.rs: ede8930eaa9d333a
  domain/knowledge/crates/knowledge/src/syntax.rs: 3daa179a0205a700
---
# Trace a decision to a declaration

## What

A developer needs to see which code still implements a design decision.

## How

Select a model, relationship or flow step and open a code link. For a uniquely identified declaration, Stopslop compares the current code with the reviewed code. If they match, Stopslop reports the current line. Otherwise Stopslop flags the change for review.

A missing file leaves other files’ links usable.

Use the qualified name or starting line for an overload. Select SQL by an inclusive range starting on a unique line. An edit to an earlier table can move the link without making it stale. An edit within the range changes its fingerprint. Repeating the opening line makes the link ambiguous.

## Why

The Goal asks agents to explain what a change must preserve. A line number alone can lead them to unrelated code after an edit.