# Requirements: the WebAssembly modules

It loads the WebAssembly modules a program runs, the grammars, package readers and rules, and the definitions of
languages that name some of them, each pinned by what it must be; and it starts the one runtime they run in. The
source of the code, the architecture and the index ask it.

## What it is given

- Where a module is, as written: a path from a root, or from `/`, or an `https://` address; and the directory of
  that root.
- The SHA-256 a module must have: as a definition gives it, or as a lock says it of each address.
- Where what is fetched is kept (`download::Cache`), and through it the network.

## What it gives back

1. **Where a module is**, as written, and where another is that is said beside it.
2. **A module's bytes**, checked against what it must be.
3. **One runtime** for every module.

## The rules it keeps

**Where.** A module is at an address when it starts with `https://`; otherwise it is a path. Said beside another, an
address or an absolute path is taken as it is, and any other path is joined to the directory the other is in, as
text: beside `languages/go.toml`, `go.wasm` is `languages/go.wasm`; beside an address, it is an address too.

**Bytes.** A file is read under the root, or from `/`. A file that has a SHA-256 given must have it: `go.wasm is not
<given>, but <found>`; one with none given is taken. An address with no SHA-256 given cannot be pinned; what is at
one is had as `download` has it: kept, or fetched and kept. A module of a lock at an address must be locked: one that
is not is refused, `<address> is not locked`.

**The runtime** keeps what it compiles on disk, so a module is compiled once, not each run. It not starting is an
error that says so.

## What is not required

- Running a module: that is for who loads it (`lang`, `packaging`, `host`), in this runtime.
