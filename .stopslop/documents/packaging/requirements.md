---
template: requirements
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
# Project package resolution

## What it is given

A root, sorted eligible paths and ordered language packs. Alias lookup takes a name, importer and candidate lookup function.

## What it gives back

One package per family and manifest with layout, exports, dependencies, membership, ancestry and linking policy. Return the first package or all workspaces matching a path.

## Rules

Use the first pack per family. Require `package.wit` and reject unversioned or incompatible `opentyped:packages` imports. A packager alone gives empty alias settings. Extra exports require a compatible alias interface. Readers receive text without disk or network access. Follow `io/requirements`, replace invalid UTF-8 and name files with read, parse or glob errors.

Read every manifest text in a family before parsing any. A read failure takes precedence over a parse failure in an earlier file. Normalize from the declaring directory. From `a`, `../../b` becomes `../b`. Follow explicit parents by manifest path or matching filename in a directory. Stop on missing, mismatched or repeated parents. Reread once with available parent texts nearest first.

The last matching directory or manifest rule decides membership. Follow all workspaces declared at a member path. Include each nested member once, even in a cycle. Missing or conflicting linking policies mean unknown.

Inherit from the manifest’s own workspace, explicit parents, then nearest workspaces if requested. First matching offer fills missing requirements and purposes. Explicit inheritance also adopts its package and source. Default purpose is use. Incomplete ancestry without a match makes inherited sources and unstated requirements unknown.

**Dependency sources**

Resolve against the same inherited manifests for the whole family. Earlier dependency choices cannot change later ones. Explicit members ignore versions. Require a unique workspace peer or, only if absent, a unique family match elsewhere.

Conditional links without peers select the registry. Multiple peers, unknown versions or missing requirements leave the source unknown. Otherwise check version fit and linking policy. Either rejection selects the registry. Both must approve a local link.

Replace only registry or unknown sources. Outside workspaces use the requester’s replacements. In the deepest applicable directory try workspace then manifest replacements, followed by peers when sharing is enabled. Require matching packages. Stated target versions must equal the requirement text. Take the first qualifying directory or address. Stop at uncertainty. Preserve explicit renames.

**Exports and aliases**

Prefer exact names, then longest prefix before `*`. Break ties by longer export pattern or earlier alias. Empty export paths close unlisted names. Explicit exclusions block broader wildcards.

Try alias kinds in order. Use the nearest directory’s first matching filename. Prefer local settings, then traverse extensions depth first in reverse order. Inherit the first explicit map whole and coverage settings independently. Listed files override exclusions.

When references exist and the importer falls outside coverage, use covering direct references. If none cover, use the configuration when it has aliases and all direct references otherwise.

Take the first available target. Only unmatched names use the base. For source importers try source alternatives before wildcard output suffixes. Preserve explicit suffixes and manifest subpaths.

If any lookup misses, carry successes to the next kind. Return the agreed result or none. Any disagreement, including a conflicting fallback, cancels resolution.

## No requirements

Installed and published packages outside the listing are out of scope.
