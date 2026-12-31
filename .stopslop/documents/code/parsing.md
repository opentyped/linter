---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - domain/parsing/crates/download/Cargo.toml
  - domain/parsing/crates/lang/Cargo.toml
  - domain/parsing/crates/lang/src/parser.rs
  - domain/parsing/crates/pack/Cargo.toml
  - domain/parsing/crates/pack/src/guest.rs
  - domain/parsing/crates/packaging/Cargo.toml
  - domain/parsing/crates/packaging/src/pack.rs
  - domain/parsing/crates/source/Cargo.toml
  - domain/parsing/crates/source/src/code.rs
  - domain/parsing/crates/wasm/Cargo.toml
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  domain/parsing/crates/download/Cargo.toml: bdc1bc33d673603a
  domain/parsing/crates/lang/Cargo.toml: 8810cabf840a2461
  domain/parsing/crates/lang/src/parser.rs: 394b6ca83e5fd459
  domain/parsing/crates/pack/Cargo.toml: 0efff3c277aeaa56
  domain/parsing/crates/pack/src/guest.rs: d8d8a89942cc5fb7
  domain/parsing/crates/packaging/Cargo.toml: e4a65fba8622fbb8
  domain/parsing/crates/packaging/src/pack.rs: 8ae8f4a72f10061b
  domain/parsing/crates/source/Cargo.toml: 4c59686fe4379cd7
  domain/parsing/crates/source/src/code.rs: f590333fac588e54
  domain/parsing/crates/wasm/Cargo.toml: bedc167ceae52558
---
# How does Stopslop read a project?

## Steps

Start with the selected files. Interpret syntax with a language definition and interpret package metadata with a manifest reader. Both are inputs to later resolution.

### Packages

| Package | Responsibility |
| --- | --- |
| `download` | Cache a verified download by its content digest. |
| `lang` | Extract syntax, declarations and references from one file. |
| `pack` | Define the interface and guest helpers for a package manager reader. |
| `packaging` | Resolve workspace membership, dependencies and import aliases from manifests. |
| `source` | Find the files in scope and assemble parsed project inputs. |
| `wasm` | Load Wasm components from pinned sources and provide the runtime. |

### Behavior

| Operation | Implementation | Result and limits |
| --- | --- | --- |
| Read project files | `source` | Collect the files and language facts in scope for the selected project. |
| Parse a file | `lang` | Produce declarations, imports and references from a source file. A grammar and language queries are available. |
| Read a manifest | `packaging` | Interpret a manifest and any inherited package metadata. |
| Read a workspace | `packaging` | Identify related packages and their workspace settings. |
| Check a version | `packaging` | Compare a version with a dependency requirement when the reader supports it. |
| Resolve import aliases | `packaging` | Read alias mappings from a configuration file. |
| Decode a package manifest | `pack` | Use the registered manifest reader with inherited values from ancestors. |
| Decode a workspace | `pack` | Return the workspace information supplied by the registered reader. |
| Decode alias settings | `pack` | Read an alias file with the provider selected for this language. |
| Compare package versions | `pack` | Ask the provider whether the selected version satisfies the requested range. |

## Checks

A single file can say that it uses a name. Resolving that name to another file requires the wider project. Check the [reader contracts](#/docs/documents/code/readers) when package ownership is wrong.
