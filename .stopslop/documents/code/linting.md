---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - apps/mcp/src/reply/architecture.rs
  - domain/linting/crates/arch/Cargo.toml
  - domain/linting/crates/arch/src/arch.rs
  - domain/linting/crates/arch/src/linter.rs
  - domain/linting/crates/command/Cargo.toml
  - domain/linting/crates/command/src/add.rs
  - domain/linting/crates/command/src/check.rs
  - domain/linting/crates/command/src/command.rs
  - domain/linting/crates/command/src/dependencies.rs
  - domain/linting/crates/command/src/describe.rs
  - domain/linting/crates/command/src/format.rs
  - domain/linting/crates/command/src/gaps.rs
  - domain/linting/crates/command/src/overview.rs
  - domain/linting/crates/command/src/place.rs
  - domain/linting/crates/command/src/upgrade.rs
  - domain/linting/crates/host/Cargo.toml
  - domain/linting/crates/host/src/inspection.rs
  - domain/linting/crates/host/src/module.rs
  - domain/linting/crates/sdk/Cargo.toml
  - domain/linting/crates/sdk/src/rule.rs
  - domain/linting/crates/setting/Cargo.toml
  - domain/linting/crates/spec/Cargo.toml
  - domain/linting/rule.wit
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  apps/mcp/src/reply/architecture.rs: f9146a64f620be89
  domain/linting/crates/arch/Cargo.toml: 41dc7e22d9790366
  domain/linting/crates/arch/src/arch.rs: 92fc627ae3402089
  domain/linting/crates/arch/src/linter.rs: a237f2c11fe0e01f
  domain/linting/crates/command/Cargo.toml: b75f7eedf436071b
  domain/linting/crates/command/src/add.rs: e4186b9a780a4520
  domain/linting/crates/command/src/check.rs: 9fc25f44e6da992a
  domain/linting/crates/command/src/command.rs: bd1ba96ef7e4cbd1
  domain/linting/crates/command/src/dependencies.rs: dbb9481dc2976ce4
  domain/linting/crates/command/src/describe.rs: efcc1c973e93de72
  domain/linting/crates/command/src/format.rs: 46b2e16754458dde
  domain/linting/crates/command/src/gaps.rs: a934abae7818771b
  domain/linting/crates/command/src/overview.rs: f930a0259d290786
  domain/linting/crates/command/src/place.rs: 9bcadf6f3d988415
  domain/linting/crates/command/src/upgrade.rs: ef1c1c7b1ad46cc5
  domain/linting/crates/host/Cargo.toml: 41794e8e056afc6e
  domain/linting/crates/host/src/inspection.rs: eb7ad9b97c725220
  domain/linting/crates/host/src/module.rs: 827d2c3e9d4f7f5d
  domain/linting/crates/sdk/Cargo.toml: 0185bdd23396724d
  domain/linting/crates/sdk/src/rule.rs: b1add77e7b642cf8
  domain/linting/crates/setting/Cargo.toml: 5518d17e739ae2f6
  domain/linting/crates/spec/Cargo.toml: fcb29a8cd9b87f49
  domain/linting/rule.wit: 269218b3923e6f7c
---
# What makes a check enforceable?

## Steps

Read the project specification, confirm the module pins and give each configured rule the facts it needs. Explain results using the corresponding rule and evidence.

### Packages

| Package | Responsibility |
| --- | --- |
| `arch` | Combine project constraints with the inspected repository. |
| `command` | Run architecture commands for terminal and agent callers. |
| `host` | Give rule components a controlled view of the project and collect findings. |
| `sdk` | Define the rule contract and expose its inputs to rule authors. |
| `setting` | Read typed directives and values from specification text. |
| `spec` | Interpret language definitions, layers, rule configuration and pins. |

### Behavior

| Operation | Implementation | Result and limits |
| --- | --- | --- |
| Explain the architecture | `command` | Show project layers, their purpose and the parts they use. |
| Inspect dependencies | `command` | Compare observed dependencies, allowed direction and order violations. |
| Describe checks | `arch` | Look up the rule first. For a language, read definitions in order and stop at the first match or error. |
| Change the specification | `arch` | Save the requested changes to project policy. A person decides which architecture to approve. |
| Pin the specification | `arch` | Record the specification and module digests used by subsequent checks. |
| Check the project | `arch` | Report violations and checks that could not run. Use a matching lock. An incomplete report cannot establish that the project passes. |
| Evaluate a rule | `host` | Ask a selected module to check project facts and collect findings. |
| Read rule documentation | `host` | Ask the module for its own description. |
| Explain file placement | `command` | Show the applicable layer and constraints for a proposed or existing path. |
| Find gaps in coverage | `command` | Group files missing a layer and distinguish unresolved imports from those that reach only a package manifest. |
| List available checks | `command` | List the available rules and languages. |
| Format the specification | `command` | Normalize valid project policy and lock it again after a change. |
| Add catalog entries | `command` | Include requested rules or languages that are missing from the specification. |
| Update catalog URLs | `command` | Move recognized official module URLs to their current counterparts. |
| Explain a policy term | `command` | Show the documentation for a named rule, language or directive. |
| Describe a rule module | `sdk` | Provide the rule documentation to a host. |
| Check repository facts | `sdk` | Run the selected rule callback on a project supplied by the host. |
| Attribute rule findings | `sdk` | Return findings with optional reference positions so the host can identify incoming violations. |

A rule that supports `check-with-targets` can report reference positions with each finding. The host checks those positions when looking for violations that point into the selected paths.

## Checks

Run `arch_check` with and without `exceptions=true` on the same paths. Totals must match. The expanded result separates allowed findings from work the developer must fix.

A registered rule still needs a matching configuration. Distinguish an unavailable check from a successful one. A finding gives the reviewer evidence and cannot authorize a change. See [the rule providers](#/docs/documents/code/rules).
