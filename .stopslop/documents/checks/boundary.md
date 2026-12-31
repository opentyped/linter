---
template: use-case
directory: domain/linting
dependencies:
  files:
  - .stopslop/stopslop.spec
  - domain/linting/crates/arch/src/checks.rs
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  domain/linting/crates/arch/src/checks.rs: 39866dca709737ee
---
# Check the agreed architecture

## What

A developer can tell whether a change respects the project boundaries the owner approved.

## How

The developer requests a check. Stopslop verifies the lock against the specification. If they disagree, Stopslop stops the check. Otherwise Stopslop runs the selected rules. If a rule reports a finding, the developer inspects the affected code. With no findings the check passes.

## Why

For example, the project allows `ontologies/`, `kg/` and `flows/` inside `.stopslop/`. A second folder for the same definitions would fail this check.

Changing the policy and fixing a violation have different consequences. The owner needs a chance to review a policy change. An automatic check that skips external programs covers fewer rules.