---
template: concepts
directory: domain/linting/crates/command
dependencies:
  directories:
  - domain/linting/crates/command
reviewed:
  domain/linting/crates/command: 7c4d6fbb2e8faeae
---
# Architecture commands and reports

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Command` | A project or catalog request. | — |
| `Line` | One release entry’s summary. | — |
| `Lines` | Summaries in release order. | `Line` |
| `Description` | One module or glossary explanation. | — |
| `Descriptions` | Explanations in request order. | `Description` |
| `Addition` | Added declarations and outstanding work. | — |
| `Enclosure` | An enclosing layer instance and checks. | — |
| `Exemption` | Ignored or test status. | — |
| `Placement` | The layers and rules for a real or proposed path. Each layer has a name, an optional level and the matching project path. | `Enclosure`, `Exemption` |
| `Size` | File and known line totals. | — |
| `Extent` | Occupied instances and inclusive size. | `Size` |
| `Directory` | A root or top-level group of unplaced files. | — |
| `Endpoint` | A layer chain qualified by instance when ambiguous. | — |
| `Overview` | Project layers, dependencies, sizes and unplaced files. | `Extent`, `Endpoint`, `Directory`, `Size` |
| `Counts` | Reference totals and earliest caller line. | — |
| `Edges` | Dependencies by layer and file pair. | `Endpoint`, `Counts` |
| `Rows` | Sibling units and ambiguous names. | — |
| `Directories` | File totals shared across the report. A folder stands for its files when all share the same gap. | — |
| `Section` | Lines for one kind of gap and the number omitted by the display limit. | — |
| `Gaps` | Nonempty coverage sections. | `Section` |
| `Asset` | A release file by root, tag and filename. | — |
| `Output` | A command message or report. | `Overview`, `Gaps`, `Placement`, `Lines`, `Descriptions`, `Addition` |
