---
template: requirements
directory: domain/parsing/crates/wasm
dependencies:
  directories:
    - domain/parsing/crates/wasm
reviewed:
  domain/parsing/crates/wasm: 9b49ef6bba4a4d03
---
# Loading WebAssembly modules

## What it is given

A root directory, module or language definition location, download cache and any explicit SHA-256 or address lock. Rule and package components may use binary or WebAssembly text format (WAT).

## What it gives back

Resolved locations, module bytes checked against any pin, a shared Wasmtime engine and compiled components.

## Rules

- Preserve the reference as written. Only `https://` introduces an address. Leave addresses and absolute paths unchanged. Join relative references textually to the containing directory. Beside a remote definition, `go.wasm` inherits its address prefix.
- Read relative files from the root and absolute files directly. The lock supplies no file digest. Enforce any explicit digest and report the path and both digests on mismatch.
- Require a digest for every address. Lock-based loading rejects unlisted addresses. Use verified cached bytes or fetch and check them before storage.
- Enable Wasmtime’s disk cache for reuse across runs. Report cache or engine startup failures. Preserve compilation diagnostics, including the offending line for malformed WAT.

## No requirements

The grammar, package and rule hosts check their own guest contracts and run the modules.
