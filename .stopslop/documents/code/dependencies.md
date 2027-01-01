---
template: process
directory: '.'
dependencies:
  files:
  - Cargo.toml
  - apps/mcp/Cargo.toml
  - apps/stopslop/Cargo.toml
  - domain/indexing/crates/graph/Cargo.toml
  - domain/indexing/crates/index/Cargo.toml
  - domain/indexing/crates/store/Cargo.toml
  - domain/knowledge/crates/knowledge/Cargo.toml
  - domain/knowledge/crates/ontology/Cargo.toml
  - domain/linting/crates/arch/Cargo.toml
  - domain/linting/crates/command/Cargo.toml
  - domain/linting/crates/host/Cargo.toml
  - domain/linting/crates/sdk/Cargo.toml
  - domain/linting/crates/spec/Cargo.toml
  - domain/linting/rules/architecture/unused/Cargo.toml
  - domain/linting/rules/code/each/Cargo.toml
  - domain/linting/rules/code/rest/Cargo.toml
  - domain/linting/rules/code/unsaid/Cargo.toml
  - domain/linting/rules/code/vague/Cargo.toml
  - domain/linting/rules/files/markdown/Cargo.toml
  - domain/linting/rules/files/siblings/Cargo.toml
  - domain/linting/rules/files/tree/Cargo.toml
  - domain/parsing/crates/download/Cargo.toml
  - domain/parsing/crates/lang/Cargo.toml
  - domain/parsing/crates/pack/Cargo.toml
  - domain/parsing/crates/packaging/Cargo.toml
  - domain/parsing/crates/source/Cargo.toml
  - domain/parsing/crates/wasm/Cargo.toml
  - domain/workflows/crates/toolbox/Cargo.toml
  - domain/workflows/crates/workflow/Cargo.toml
reviewed:
  Cargo.toml: ebfd93d842bb0418
  apps/mcp/Cargo.toml: 7754bbb1a68cbec3
  apps/stopslop/Cargo.toml: 137e2865031ca406
  domain/indexing/crates/graph/Cargo.toml: 2eeca92a8efecc4e
  domain/indexing/crates/index/Cargo.toml: f3032b63896c3063
  domain/indexing/crates/store/Cargo.toml: 8a471c742ef4deb7
  domain/knowledge/crates/knowledge/Cargo.toml: d90d6d5d818343d5
  domain/knowledge/crates/ontology/Cargo.toml: 3cf988e6bc76e681
  domain/linting/crates/arch/Cargo.toml: 41dc7e22d9790366
  domain/linting/crates/command/Cargo.toml: b75f7eedf436071b
  domain/linting/crates/host/Cargo.toml: 41794e8e056afc6e
  domain/linting/crates/sdk/Cargo.toml: 0185bdd23396724d
  domain/linting/crates/spec/Cargo.toml: fcb29a8cd9b87f49
  domain/linting/rules/architecture/unused/Cargo.toml: fb0f3936543ae317
  domain/linting/rules/code/each/Cargo.toml: 3baeb75ea5fd6f01
  domain/linting/rules/code/rest/Cargo.toml: b9bf89c86d9e1d91
  domain/linting/rules/code/unsaid/Cargo.toml: c00f5651da9030e8
  domain/linting/rules/code/vague/Cargo.toml: 387efb4d4e570e85
  domain/linting/rules/files/markdown/Cargo.toml: 0c61f4b57ffabbb6
  domain/linting/rules/files/siblings/Cargo.toml: ded6e683938f044d
  domain/linting/rules/files/tree/Cargo.toml: f94867c7a0e697f2
  domain/parsing/crates/download/Cargo.toml: bdc1bc33d673603a
  domain/parsing/crates/lang/Cargo.toml: 8810cabf840a2461
  domain/parsing/crates/pack/Cargo.toml: 0efff3c277aeaa56
  domain/parsing/crates/packaging/Cargo.toml: e4a65fba8622fbb8
  domain/parsing/crates/source/Cargo.toml: 4c59686fe4379cd7
  domain/parsing/crates/wasm/Cargo.toml: bedc167ceae52558
  domain/workflows/crates/toolbox/Cargo.toml: 168701dafdc12dc8
  domain/workflows/crates/workflow/Cargo.toml: d313c2cfca897d8f
---
# Which packages depend on one another?

## Steps

Find the consumer in the left column. Its manifest declares the packages on the right. Follow one of those packages to see what the consumer needs. Development dependencies support tests and are shown separately. The [extension lists](#/docs/documents/code/rules) and [manifest readers](#/docs/documents/code/readers) already show their respective bindings to `sdk` and `pack`.

| Consumer | Production dependencies | Tests |
| --- | --- | --- |
| `arch` | `download`, `error`, `graph`, `hash`, `host`, `lang`, `source`, `spec`, `store`, `wasm` | — |
| `command` | `arch`, `download`, `error`, `graph`, `host`, `path`, `spec` | — |
| `download` | `error`, `hash` | — |
| `graph` | `lang`, `packaging`, `path`, `position`, `source`, `text` | `download`, `wasm` |
| `host` | `error`, `graph`, `packaging`, `path`, `position`, `spec`, `wasm` | — |
| `index` | `download`, `error`, `graph`, `hash`, `io`, `position`, `source`, `store` | — |
| `knowledge` | `error`, `hash`, `lang`, `ontology`, `source`, `store` | — |
| `lang` | `hash`, `position`, `text` | — |
| `mcp` | `download`, `error`, `toolbox`, `workflow` | `arch` |
| `ontology` | `hash` | — |
| `pack` | `position` | — |
| `packaging` | `io`, `lang`, `path`, `text`, `wasm` | — |
| `rule-each` | `text` | — |
| `rule-markdown` | `path` | — |
| `rule-rest` | `text` | — |
| `rule-siblings` | `text` | — |
| `rule-tree` | `text` | — |
| `rule-unsaid` | `text` | — |
| `rule-unused` | `text` | — |
| `rule-vague` | `text` | — |
| `sdk` | `path`, `position`, `setting` | — |
| `source` | `download`, `error`, `hash`, `io`, `lang`, `packaging`, `path`, `position`, `wasm` | — |
| `spec` | `hash`, `path`, `position`, `setting` | — |
| `stopslop (Cargo)` | `arch`, `command`, `download`, `error`, `graph`, `host`, `index`, `io`, `knowledge`, `spec`, `store`, `toolbox`, `workflow` | — |
| `store` | `error`, `graph`, `hash`, `io`, `position`, `source`, `text` | `lang` |
| `toolbox` | `command`, `download`, `error`, `index`, `knowledge`, `store`, `text`, `workflow` | — |
| `wasm` | `download`, `hash`, `path` | — |
| `workflow` | `arch`, `download`, `error`, `hash`, `knowledge`, `snapshots`, `source`, `spec`, `store`, `text` | — |

## Checks

Regenerate the workspace inventory with `cargo metadata --no-deps --format-version 1`. Examine the relevant import before treating a declared dependency as a live call. VS Code invokes the CLI through a subprocess and the browser accesses HTTP. Neither interaction needs a Cargo dependency.

The table lists workspace packages only. They share the version in the root `Cargo.toml`. A release bump changes their lockfile entries together. For example, `knowledge` uses `source` to read a file and Rayon to share declaration checks across workers. Only `source` has its own row here.
