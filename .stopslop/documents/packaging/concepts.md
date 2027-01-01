---
template: concepts
directory: domain/parsing/crates/packaging
dependencies:
  files:
  - domain/parsing/package.wit
  directories:
  - domain/parsing/crates/packaging
reviewed:
  domain/parsing/crates/packaging: 522cc05a8f6af48c
  domain/parsing/package.wit: c25c4c54c31d083d
---
# Project packages, workspaces and aliases

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Listing` | A project root and sorted eligible paths. | — |
| `Pack` | A loaded package reader with optional alias support. | — |
| `contract::manifests::Manifest` | One file’s package and workspace declarations. | — |
| `ManifestMap` | One family’s manifests by path. | `contract::manifests::Manifest` |
| `Members` | Ordered workspace inclusion and exclusion rules. | — |
| `Linking` | Policy for taking dependencies from workspace peers. | — |
| `Workspace` | A family’s member rules, offers and replacements. | `Members`, `Linking` |
| `Workspaces` | Workspaces in declaration order. A path can identify several workspaces, including ones from different families. | `Workspace` |
| `WorkspaceId` | A workspace’s position in that collection. | — |
| `Membership` | Direct and nested memberships by manifest path. | `Workspaces`, `WorkspaceId` |
| `Ancestry` | Ordered workspaces whose offers a manifest inherits, with a flag for missing parents or terms. | `WorkspaceId` |
| `Resolver` | Matches each dependency against one family’s inherited declarations by name or directory. The choice for one package leaves later candidates unchanged. | `ManifestMap`, `Membership`, `Pack` |
| `alias::Alias` | A name pattern and ordered target paths. | — |
| `alias::Aliases` | Mappings in tie-breaking order. | `alias::Alias` |
| `alias::Coverage` | File selection rules for one configuration. | — |
| `alias::File` | Effective alias settings with direct references. | `alias::Aliases`, `alias::Coverage` |
| `FileMap` | One alias kind’s preferred configurations by directory and source suffix alternatives. | `alias::File` |
| `alias::Files` | One family’s alias configurations in kind order. | `FileMap` |
| `Exports` | Exported paths and policy for unlisted names. | `alias::Aliases` |
| `Package` | A resolved manifest with distinct inheritance and membership lists. | `contract::manifests::Manifest`, `WorkspaceId`, `Exports`, `Linking` |
| `Packages` | Project packages by family and manifest path. | `Package` |
| `Project` | Package information for all families under one root. | `Packages`, `Workspaces`, `alias::Files` |
