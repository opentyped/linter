---
template: concepts
directory: domain/linting/crates/sdk
dependencies:
  files:
  - domain/linting/rule.wit
  directories:
  - domain/linting/crates/sdk
reviewed:
  domain/linting/crates/sdk: 25fe837d2685c6a8
  domain/linting/rule.wit: 269218b3923e6f7c
---
# Rule checks and repository evidence

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Path` | A project-relative path. | — |
| `Layer` | An ordered layer chain. | — |
| `Instance` | A layer at one path. | `Layer`, `Path` |
| `Instances` | Enclosing layers, outermost first. | `Instance` |
| `Package` | The nearest applicable package. | `Path` |
| `Home` | Instance and manifest identity. | `Path` |
| `File` | One path’s metadata and placement. | `Path`, `Instances`, `Package` |
| `Repository` | Cached project file metadata. | `Path`, `File` |
| `Area` | One check’s file scope. | `Layer`, `Path` |
| `Location` | A check or source position. | `Path` |
| `Finding` | A violation with optional evidence. | `Location` |
| `FindingGroups` | Findings grouped within one file. | `Finding` |
| `Refusal` | Why a check cannot proceed. | — |
| `Verdict` | Ordered findings or refusal. | `Finding`, `Refusal` |
| `Filter` | Path alternatives. Each invalid or unmatched part produces its own finding. | `Finding` |
| `Modules` | Module selection patterns. | — |
| `Kinds` | Requested declaration categories. | — |
| `Languages` | Kinds supported by project languages. | — |
| `Id` | A project-wide declaration number. | — |
| `Symbol` | A named, located definition. | `Path` |
| `Span` | First line and length excluding nested tests. | — |
| `Param` | A non-receiver parameter. | `Symbol` |
| `Name` | A name with component boundaries. | — |
| `Pattern` | Name patterns in priority order. The first matching entry identifies the rule that matched. | — |
| `Target` | A reference destination. | `Path` |
| `Origin` | One re-exported external source. | `Name`, `Target` |
| `Origins` | Alternative re-export sources. | `Origin` |
| `Reference` | An import or use. | `Name`, `Origins`, `Target`, `Path` |
| `Resolution` | A receiver or implemented type’s target. | `Target`, `Symbol` |
| `Signature` | Written and resolved types. | `Param`, `Symbol`, `Id`, `Resolution` |
| `Declaration` | A file or definition. | `Id`, `Symbol`, `Span`, `Signature` |
| `Usage` | One function or method use. | `Id`, `Path` |
| `Piece` | One syntax occurrence. | `Id` |
| `Pieces` | Syntax occurrences in source order. | `Piece` |
| `Code` | Production code queries. | `Path` |
| `Purpose` | A dependency’s role. | — |
| `Source` | A dependency’s origin. | `Path` |
| `Dependency` | One package requirement. | `Purpose`, `Source` |
| `Offer` | An inheritable workspace dependency. | `Path`, `Dependency` |
| `Manifest` | Package requirement queries. | `Path` |
| `Command` | A program invocation. | `Path` |
| `Run` | Command output and termination. | `Command` |
| `Programs` | Permitted command access. | — |
| `Context` | One check’s settings and services. | `Area`, `Repository`, `Programs` |
