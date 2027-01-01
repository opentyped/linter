---
template: use-case
directory: '.'
dependencies:
  files:
  - domain/linting/rules/code/single/lib.rs
  - domain/linting/rules/code/wrapper/lib.rs
reviewed:
  domain/linting/rules/code/single/lib.rs: 0ace776da54b90c4
  domain/linting/rules/code/wrapper/lib.rs: 9521b67ced825d8f
---
# Why did this helper trigger two rules?

## What

A private Rust helper can trip either of two checks, both or neither.

## How

The wrapper rule flags a private free function that forwards each parameter exactly once. In this example, running(child) returns matches!(child.try_wait(), Ok(None)). It triggers wrapper. The same expression in Monitor::active(child) inside impl does not. With the threshold at four, single needs at least four explicit arguments and just one direct use in the same file. It can flag a private method too. total(a,b,c,d) computes a.max(b) + c + d, so only single flags it. forward(a,b,c,d) delegates to total. With one call to each, both rules flag forward. Add a second call to forward in the same caller and only wrapper still flags forward.

## Why

A finding invites review. Inline a pass-through or move a calculation to the type that owns the inputs.