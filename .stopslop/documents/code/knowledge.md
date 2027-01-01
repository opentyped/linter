---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - domain/knowledge/crates/knowledge/Cargo.toml
  - domain/knowledge/crates/knowledge/src/browse.rs
  - domain/knowledge/crates/knowledge/src/discussion.rs
  - domain/knowledge/crates/knowledge/src/edit.rs
  - domain/knowledge/crates/knowledge/src/flows.rs
  - domain/knowledge/crates/knowledge/src/flows/read.rs
  - domain/knowledge/crates/knowledge/src/manage.rs
  - domain/knowledge/crates/knowledge/src/notes.rs
  - domain/knowledge/crates/knowledge/src/ontologies.rs
  - domain/knowledge/crates/knowledge/src/project.rs
  - domain/knowledge/crates/knowledge/src/questions.rs
  - domain/knowledge/crates/knowledge/src/references.rs
  - domain/knowledge/crates/knowledge/src/view.rs
  - domain/knowledge/crates/ontology/Cargo.toml
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  domain/knowledge/crates/knowledge/Cargo.toml: d90d6d5d818343d5
  domain/knowledge/crates/knowledge/src/browse.rs: 32d022025ad1be94
  domain/knowledge/crates/knowledge/src/discussion.rs: 9709f7c77090d34a
  domain/knowledge/crates/knowledge/src/edit.rs: 13cec94e7571816c
  domain/knowledge/crates/knowledge/src/flows.rs: b9a254aea2c72754
  domain/knowledge/crates/knowledge/src/flows/read.rs: fb33ead319c97778
  domain/knowledge/crates/knowledge/src/manage.rs: 1ba006a26fe88840
  domain/knowledge/crates/knowledge/src/notes.rs: 0b2cbae1183ddf35
  domain/knowledge/crates/knowledge/src/ontologies.rs: 6204ea0642a00944
  domain/knowledge/crates/knowledge/src/project.rs: 48e362545e2bb634
  domain/knowledge/crates/knowledge/src/questions.rs: 07ab394addc24389
  domain/knowledge/crates/knowledge/src/references.rs: ad5552131aa81968
  domain/knowledge/crates/knowledge/src/view.rs: f11c59c205a42715
  domain/knowledge/crates/ontology/Cargo.toml: 3cf988e6bc76e681
---
# Can someone trace a design decision?

## Steps

Read the ontology, identify one operation and inspect the source of each relationship. Follow the links into the working code before relying on an old claim.

### Packages

| Package | Responsibility |
| --- | --- |
| `knowledge` | Resolve design citations, revisions and code links for one project. |
| `ontology` | Validate typed facts, project their meanings and simulate processes. |

### Behavior

| Operation | Implementation | Result and limits |
| --- | --- | --- |
| Inspect an ontology | `knowledge` | Explain valid entities and links and list the graphs using them. |
| Define an ontology | `knowledge` | Save a project vocabulary or override. All affected graphs must still validate. An incompatible edit leaves the previous vocabulary intact. |
| Manage graphs | `knowledge` | Create, copy, revise or restore one named graph. Restoring a revision requires a matching working revision. |
| Trace design evidence | `knowledge` | Relate a design decision to its document, code links and affected entities. |
| Change a graph | `knowledge` | Update typed entities and relationships. References and citations must remain valid. Invalid changes leave the graph unchanged. |
| Link design to code | `knowledge` | Resolve files, source ranges or declarations for a graph or flow. |
| Read design feedback | `knowledge` | Find feedback by author, graph or flow. |
| Discuss a design | `knowledge` | Attach feedback to a decision, node or flow step without asserting a new fact. |
| Compare word senses | `knowledge` | Inspect candidate senses and their broader meanings for the proposed terms. |
| Evaluate a policy | `knowledge` | Decide whether the supplied facts satisfy a policy. Missing evidence must not authorize an action. |
| Inspect flows | `knowledge` | Find procedures that visit a selected graph or node. |
| Define a flow | `knowledge` | Save a process with decisions and exits, or remove that process. |
| Simulate a scenario | `knowledge` | Return the visited steps, state and modeled outcome. Inputs must match the selected flow. The model cannot establish what the implementation did. |
| List design graphs | `knowledge` | List the saved graphs and their named revisions. |
| Load a design for display | `knowledge` | Open a graph revision or the ontology catalog, with review status and available links. |

## Checks

An ontology controls which claims are valid. A graph holds the claims. A flow describes a particular process using graph nodes. A successful simulation only checks the submitted model.

Link one claim to two declarations. Rename one and reopen the graph. The original link reports a missing declaration. The other link still opens the current code.

Link a declaration and a range in the same file. Introduce a syntax error below the range. The declaration becomes unavailable. The unchanged range still reports its current line. Fix the syntax and check both links again.
