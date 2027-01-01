---
template: concepts
directory: domain/parsing/crates/pack
dependencies:
  files:
  - domain/parsing/package.wit
  directories:
  - domain/parsing/crates/pack
reviewed:
  domain/parsing/crates/pack: d80c9e710d275e60
  domain/parsing/package.wit: c25c4c54c31d083d
---
# Package readers and manifest declarations

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Text` | One package file’s text and line index. `line_of` takes a byte offset after the leading byte order mark and returns a one-based line. | — |
| `Pack` | One package manager’s manifest, workspace and alias readers with its version comparison function. | — |
| `Version` | A stated, omitted or unknown package or replacement-target version. | — |
| `Requirement` | The versions a dependency accepts, with distinct states for omitted and unknown constraints. | — |
| `Fit` | A yes, no or unknown answer to whether a version satisfies a requirement. | — |
| `Source` | Where a dependency comes from, including a workspace member or an inherited offer. | — |
| `Name` | A dependency’s own name, a manifest alias or no package name when code names namespaces directly. | — |
| `Purpose` | A dependency’s intended use, such as building or testing the package. | — |
| `Dependency` | A required or optional package named at a particular manifest line. | `Name`, `Requirement`, `Purpose`, `Source` |
| `Replacement` | A substitute for selected or all versions, optionally bound by the original version requirement. | `Version`, `Dependency` |
| `Offer` | One dependency paired with the name a workspace member requests. | `Dependency` |
| `Offers` | A workspace’s catalog of dependency offers, marked complete or partial. | `Offer` |
| `Pattern` | One glob that includes or excludes workspace members. | — |
| `Members` | A workspace’s default for the root directory and its ordered membership patterns. | `Pattern` |
| `Linking` | When a workspace member can satisfy another member’s dependency in place of the registry. | — |
| `Reach` | Whether a member’s replacements apply to that member alone or to the whole workspace. | — |
| `Workspace` | A group of packages with shared dependency offers, linking and replacement rules. | `Members`, `Linking`, `Offers`, `Replacement`, `Reach` |
| `Entry` | One exported name and its path relative to the manifest, empty for a blocked export. | — |
| `Layout` | A package’s source roots, program directories and export entries. | `Entry` |
| `Place` | A relative path to a parent manifest or its directory, with optional package name and version checks. | — |
| `Parent` | The nearest workspace, a specified manifest or an inheritance source outside the project. | `Place` |
| `Visibility` | Which other packages a package’s code may name. | — |
| `Manifest` | One file’s package declarations, inheritance, dependencies, visibility and optional workspace. | `Version`, `Parent`, `Workspace`, `Layout`, `Dependency`, `Visibility`, `Replacement` |
| `aliases::Location` | A path relative to the file that declares it or the file that extends it. | — |
| `aliases::File` | Candidate names for one alias file beside the referring file or inside a package. | — |
| `aliases::Alias` | One name pattern with its target paths in order of preference. | `aliases::Location` |
| `aliases::Coverage` | The named files and globs that determine where alias settings apply. | `aliases::Location` |
| `aliases::Settings` | The rules one alias file declares for naming and locating project files. | `aliases::File`, `aliases::Location`, `aliases::Alias`, `aliases::Coverage` |
