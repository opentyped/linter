---
template: use-case
directory: '.'
---
# Check the impact of a feature

## What

A developer can check whether an edit preserves the rest of the system.

## How

Consider a change to an endpoint. The developer finds the code, traces callers and checks affected tests. The developer checks the architecture. In this example a reviewer adds a source annotation if a boundary is crossed. The developer reviews the document linked to the change either way.

## Why

Changing a public entry point can affect a distant caller. A correct result can still cross a boundary the owner promised to keep.