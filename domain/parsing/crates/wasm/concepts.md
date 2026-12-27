# Concepts: the WebAssembly modules

Designed from `requirements.md`; this says the code as it is. Two namespaces: `module` (`wasm::module::Pin`), what
a program loads, and `runtime` (`wasm::runtime::start`), what it runs in. Callers name both with the crate, as a
`Location` or a `runtime` alone would be guessed as something of the code read.

## 1. The concepts

### Primitive values

- **`module::Location`**: where a module is, as written: `File(path)` from the root or from `/`, or
  `download::Address`. *Asked:* `From<&str>` (a text starting with `https://` is an address), `beside(text)`: an
  address or an absolute path as it is, any other path joined as text to the directory this one is in (beside an
  address, an address), `Display` as written.

### Entities

- **`module::Pin`**: a module with what it must be: `File { path, sha256: Option }` or `Address { address, sha256 }`,
  so an address without a SHA-256 cannot be. *Asked:* `new(location, sha256)`, the one place a pin is built (none
  for an address without a SHA-256), `load(root, cache)`: a file read under the directory `root`, refused when a
  given SHA-256 is not it, as `Sha256::check` tells it
  (`<path>: expected sha256 <a>, found <b>`); an address through `Address::load`. `load` gives the
  bytes: no caller asks for the SHA-256 they were checked against.
- **`module::PinMap`**: the SHA-256 of each address, as a lock says; in `pin.rs`, beside `Pin`. *Asked:*
  `pin(location)`: the SHA-256 the lock gives an address, none for a file, then `Pin::new`; an address the lock does
  not give is refused, `<address> is not locked`. Made `FromIterator<(Address, Sha256)>` by `arch`.
- **`runtime::start() -> Engine`**: the program's one WebAssembly runtime (`runtime::Engine` is wasmtime's). It keeps
  what it compiles in wasmtime's own cache. No `Runtime` type would only hold the engine.
- **`runtime::compile_component(engine, wasm)`** compiles a rule or pack. Binary input stays borrowed. WAT is
  decoded before compilation so test-only WIT encoder features do not rebuild Wasmtime.
  Each caller checks its own guest contract.

## 2. The order

| Layer | Namespace | Uses |
|---|---|---|
| 0 | `runtime` | wasmtime, wat |
| 0 | `module::location` (Location) | `download::Address` |
| 1 | `module::pin` (Pin, PinMap) | 0, `download`, `hash::Sha256` |

Every edge points down, and out of the crate only to `download` and `hash`: nothing here knows the code read.

## 3. The main flow

```
pin.load(root, cache):
  File { path, sha }:    bytes ← read(root / path); if sha: sha.check(bytes), or refused
  Address { a, sha }:    a.load(sha, cache)
```

## Decided

- `Pin::load` takes the directory of the root, as `packaging::Listing` does, and reads the file itself: `source::Root`
  is above this crate, since `source::Languages` loads its modules here. A path is joined to the root, or taken as
  it is when absolute.
- Definitions of languages are TOML, not WebAssembly, but a spec names them, and is locked to them, as it does
  modules: their `Location` and `Pin` are the same, so they are here too.
- The runtime keeps what it compiles in wasmtime's own cache, not in `download::Cache`.
