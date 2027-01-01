---
template: concepts
directory: domain/linting/crates/arch
dependencies:
  directories:
  - domain/linting/crates/arch
reviewed:
  domain/linting/crates/arch: ba0e8b2e36d222ca
---
# Project checks, architecture units and release catalog

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Arch` | A project root, spec text and module cache. | — |
| `NoLock` | A missing lock or mismatched spec digest. | — |
| `PinPolicy` | The choice to preserve or refresh pins. | — |
| `SpecWriter` | Exclusive access to the project specification and its pins. | — |
| `Draft` | A replacement spec or lock and the file version it may replace. | — |
| `Modules` | Rules and language definitions loaded for one project with the pins read from one lock. Local files can also be read before locking. | `Arch` |
| `Linter` | Runs rules against the project’s parsed specification and modules. For example, a layer rule checks an import against the package that the workspace selected. | `Modules` |
| `ModuleDescription` | Module documentation with a digest for rules. | — |
| `checks::Inputs` | Project, file and module identities. | — |
| `checks::Checked` | A timed, reusable rule report. | `checks::Inputs` |
| `Checks` | One server’s last successful program-free report. | `checks::Checked` |
| `levels::Boundary` | A unit’s identity among siblings. | — |
| `levels::Unit` | A ranked file group with dependencies and subunits. | `levels::Boundary` |
| `levels::Layout` | Ranked project units and resolved runtime calls. | `levels::Unit` |
| `catalog::Example` | Sample checks and findings. | — |
| `catalog::Subject` | A rule category. | — |
| `catalog::Kind` | A categorized rule with example or a language definition. | `catalog::Subject`, `catalog::Example` |
| `catalog::Entry` | A named release module with URL and optional digest. | `catalog::Kind` |
| `catalog::Catalog` | One release’s ordered modules. | `catalog::Entry` |
