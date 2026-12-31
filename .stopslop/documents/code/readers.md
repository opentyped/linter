---
template: process
directory: '.'
dependencies:
  files:
  - domain/parsing/crates/pack/src/contract.rs
  - domain/parsing/crates/pack/src/guest.rs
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
  - domain/parsing/packs/maven/lib.rs
  - domain/parsing/packs/npm/Cargo.toml
  - domain/parsing/packs/npm/lib.rs
  - domain/parsing/packs/pubspec/Cargo.toml
  - domain/parsing/packs/pubspec/lib.rs
  - domain/parsing/packs/pyproject/Cargo.toml
  - domain/parsing/packs/pyproject/lib.rs
reviewed:
  domain/parsing/crates/pack/src/contract.rs: cddac1c2ffb5ca73
  domain/parsing/crates/pack/src/guest.rs: d8d8a89942cc5fb7
  domain/parsing/crates/packaging/src/project.rs: e9dc65c62f28cf2c
  domain/parsing/package.wit: c25c4c54c31d083d
  domain/parsing/packs/cargo/Cargo.toml: fc0d450802df491d
  domain/parsing/packs/cargo/lib.rs: 024788c3b75f34e5
  domain/parsing/packs/composer/Cargo.toml: 2378c4da00809beb
  domain/parsing/packs/composer/lib.rs: 180a51ac4dfc6330
  domain/parsing/packs/dotnet/Cargo.toml: 6c8dfeed12c0be4c
  domain/parsing/packs/dotnet/lib.rs: 269784b505fdbb2f
  domain/parsing/packs/foundry/Cargo.toml: 26ef9f6c77dffafa
  domain/parsing/packs/foundry/lib.rs: 4cb14c31b9140a4a
  domain/parsing/packs/gomod/Cargo.toml: 16afeb4165a99e8d
  domain/parsing/packs/gomod/lib.rs: ef76835fd8020f48
  domain/parsing/packs/maven/Cargo.toml: da6f59535bb709d0
  domain/parsing/packs/maven/lib.rs: 8d4c2ab2cc443520
  domain/parsing/packs/npm/Cargo.toml: 7676e6379094eaaf
  domain/parsing/packs/npm/lib.rs: b4562aeab9a177c7
  domain/parsing/packs/pubspec/Cargo.toml: 71e8e5064a099704
  domain/parsing/packs/pubspec/lib.rs: a6558274965c6eaf
  domain/parsing/packs/pyproject/Cargo.toml: 0ff52f868e5cc888
  domain/parsing/packs/pyproject/lib.rs: c4864f2ef3171c6d
---
# How is a package manager added?

## Steps

Each provider registers its own handlers. Foundry reads remappings alone. An npm reader can also answer workspace and version questions. The common host asks for package and workspace information and can test whether a version fits. Alias handling depends on the selected reader.

The `pack` crate defines the guest bindings for `domain/parsing/package.wit`. Each provider below depends on `pack` to implement that contract.

### Manifest readers

| Package | Responsibility | Registered handlers |
| --- | --- | --- |
| `pack-cargo` | Read Cargo.toml for Cargo. | manifest, fits |
| `pack-composer` | Read composer.json for Composer. | manifest, fits |
| `pack-dotnet` | Read .csproj for .NET. | manifest |
| `pack-foundry` | Read import remappings from remappings.txt or foundry.toml. | alias-file |
| `pack-gomod` | Read go.mod for Go. | manifest, workspace, fits |
| `pack-maven` | Read pom.xml for Maven. | manifest, fits |
| `pack-npm` | Read package.json for npm. | manifest, workspace, fits, alias-file |
| `pack-pubspec` | Read pubspec.yaml for Dart. | manifest, fits |
| `pack-pyproject` | Read pyproject.toml for Python. | manifest |

### Reader selection

Only the first configured reader for each language family is used when reading a project.

## Checks

The first configured reader for each language family is used. A second reader for the same family can go unused. Check the configured language and package definitions, then verify behavior with a manifest that exercises inheritance or aliases.
