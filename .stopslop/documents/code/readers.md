---
template: process
directory: '.'
dependencies:
  files:
  - domain/parsing/crates/pack/src/contract.rs
  - domain/parsing/crates/pack/src/guest.rs
  - domain/parsing/crates/pack/src/text.rs
  - domain/parsing/crates/packaging/src/project.rs
  - domain/parsing/package.wit
  - domain/parsing/packs/cargo/Cargo.toml
  - domain/parsing/packs/cargo/lib.rs
  - domain/parsing/packs/composer/Cargo.toml
  - domain/parsing/packs/composer/lib.rs
  - domain/parsing/packs/dotnet/Cargo.toml
  - domain/parsing/packs/dotnet/lib.rs
  - domain/parsing/packs/foundry/Cargo.toml
  - domain/parsing/packs/foundry/lib.rs
  - domain/parsing/packs/gomod/Cargo.toml
  - domain/parsing/packs/gomod/lib.rs
  - domain/parsing/packs/maven/Cargo.toml
  - domain/parsing/packs/maven/chain.rs
  - domain/parsing/packs/maven/lib.rs
  - domain/parsing/packs/maven/pom.rs
  - domain/parsing/packs/npm/Cargo.toml
  - domain/parsing/packs/npm/lib.rs
  - domain/parsing/packs/pubspec/Cargo.toml
  - domain/parsing/packs/pubspec/lib.rs
  - domain/parsing/packs/pyproject/Cargo.toml
  - domain/parsing/packs/pyproject/lib.rs
reviewed:
  domain/parsing/crates/pack/src/contract.rs: cddac1c2ffb5ca73
  domain/parsing/crates/pack/src/guest.rs: d8d8a89942cc5fb7
  domain/parsing/crates/pack/src/text.rs: 5d1593c6c3ba8581
  domain/parsing/crates/packaging/src/project.rs: 11b2a5a0186e6347
  domain/parsing/package.wit: c25c4c54c31d083d
  domain/parsing/packs/cargo/Cargo.toml: fc0d450802df491d
  domain/parsing/packs/cargo/lib.rs: 0864ce2513a72855
  domain/parsing/packs/composer/Cargo.toml: 2378c4da00809beb
  domain/parsing/packs/composer/lib.rs: 180a51ac4dfc6330
  domain/parsing/packs/dotnet/Cargo.toml: 6c8dfeed12c0be4c
  domain/parsing/packs/dotnet/lib.rs: f656075e6fc55729
  domain/parsing/packs/foundry/Cargo.toml: 26ef9f6c77dffafa
  domain/parsing/packs/foundry/lib.rs: 4cb14c31b9140a4a
  domain/parsing/packs/gomod/Cargo.toml: 16afeb4165a99e8d
  domain/parsing/packs/gomod/lib.rs: ef76835fd8020f48
  domain/parsing/packs/maven/Cargo.toml: da6f59535bb709d0
  domain/parsing/packs/maven/chain.rs: ba37327e073fcd1e
  domain/parsing/packs/maven/lib.rs: d374d28ca3f53e1f
  domain/parsing/packs/maven/pom.rs: 3a7c35fe2b6afcf8
  domain/parsing/packs/npm/Cargo.toml: 7676e6379094eaaf
  domain/parsing/packs/npm/lib.rs: b4562aeab9a177c7
  domain/parsing/packs/pubspec/Cargo.toml: 71e8e5064a099704
  domain/parsing/packs/pubspec/lib.rs: a6558274965c6eaf
  domain/parsing/packs/pyproject/Cargo.toml: 0ff52f868e5cc888
  domain/parsing/packs/pyproject/lib.rs: 0648997243283d85
---
# How is a package manager added?

## Steps

Each provider registers its own handlers. Foundry reads remappings alone. An npm reader can also answer workspace and version questions. The common host asks for package and workspace information and can test whether a version fits. Alias handling depends on the selected reader.

The `pack` crate defines the guest bindings for `domain/parsing/package.wit`. Each provider below depends on `pack` to implement that contract.

### Manifest readers

| Package | Responsibility | Registered handlers |
| --- | --- | --- |
| `pack-cargo` | Read `Cargo.toml`. A package named `my-lib` keeps its published name in dependencies and uses `my_lib` in code. | manifest, fits |
| `pack-composer` | Read composer.json for Composer. | manifest, fits |
| `pack-dotnet` | Read .csproj for .NET. | manifest |
| `pack-foundry` | Read import remappings from remappings.txt or foundry.toml. | alias-file |
| `pack-gomod` | Read go.mod for Go. | manifest, workspace, fits |
| `pack-maven` | Read pom.xml for Maven. | manifest, fits |
| `pack-npm` | Read package.json for npm. | manifest, workspace, fits, alias-file |
| `pack-pubspec` | Read pubspec.yaml for Dart. | manifest, fits |
| `pack-pyproject` | Read `pyproject.toml`. Poetry enriches the first matching name and purpose. Each use takes the first matching uv source in parser order. A workspace keeps every source. | manifest |

### Reader selection

Only the first configured reader for each language family is used when reading a project.

## Checks

For a Maven dependency without a version, supply a parent and a child that both manage it. The closest declaration wins. For a .NET project, place a package reference after a byte order mark and a blank line. The line number should still point to the reference.

Check the configured language order. Give a member an inherited dependency or an alias that points at a sibling. Confirm the import resolves to the intended package. Include a same-named package outside the workspace to catch lookups that take the first match.
