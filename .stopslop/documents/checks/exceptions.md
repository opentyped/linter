---
template: use-case
directory: domain/linting
dependencies:
  files:
  - domain/linting/crates/arch/src/checks.rs
reviewed:
  domain/linting/crates/arch/src/checks.rs: 2d05b5a7bf0881c8
---
# Decide whether an exception applies

## What

A developer can justify an exception to a particular rule and still see problems the exception cannot cover.

## How

The developer writes a source directive naming a rule and giving a reason. The source edit invalidates any cached report. Stopslop runs the rule again and checks the directive against the finding’s rule and location. A firm finding stays open. An ordinary finding with a matching valid directive becomes an exception. Otherwise the finding stays open.

## Why

A targeted exception lets an intentional design choice stand without switching off checks for unrelated code.