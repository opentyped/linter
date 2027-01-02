---
template: requirements
directory: domain/knowledge/crates/knowledge
dependencies:
  files:
  - domain/knowledge/ontologies/code.yaml
  - domain/knowledge/ontologies/database.yaml
  directories:
  - domain/knowledge/crates/knowledge
reviewed:
  domain/knowledge/crates/knowledge: e7fd26a909dbcc20
  domain/knowledge/ontologies/code.yaml: d3e6410ba5933c99
  domain/knowledge/ontologies/database.yaml: bf7d4039d10bbd8f
---
# Trace design decisions to source

## What it is given

A project checkout, a question and the revision of the item being edited. Supply exact document quotations for requirements and procedures. Locate code by file, named declaration or inclusive line range.

## What it gives back

A graph with typed entities, relationships, open questions, supporting quotations and implementation links. The overview orders key relationships for a new reader. A process lists the graph nodes its steps visit. An edit returns its own revision and the affected IDs.

## Rules

Report the graph name separately from its ontology. When a name differs only in case, suggest the stored spelling and let the caller retry. Never silently open a different graph.

Choose one ontology for each graph. Store project definitions in `.stopslop/ontologies/`, working graphs in `.stopslop/kg/` and independent flows in `.stopslop/flows/`. Use one YAML file per item. A project may override a built-in definition. Check dependent graphs before changing it or restoring the built-in.

The ontology can describe a card view. Database opens on tables with their columns. Code opens on the full graph and offers package cards with their operations. Both views use the same entities and relationships.

Organize related entities in named containers within the graph. Each entity may belong to one container or stand alone. On save, an omitted container map preserves the groups. A supplied map replaces them. Removing an entity clears its membership and drops any group left empty. Removing a container preserves its entities, links, notes and flow references.

For a database, distinguish declared columns from implicit columns used in joins. Identify the primary key and pair the columns of a foreign key in order. Separate application joins from database constraints. Record the update and delete actions of each foreign key. Connect a model field to its stored column and a statement to the tables it reads or changes.

For code, identify who decides the behavior and which package implements it. A domain owns decisions shared across callers. A program can own host-specific actions, such as when to show feedback or start an editor check. Record the programs a package builds separately from its declared dependencies. Link each public entry to its operation. Link a caller to an entry the chosen interface exposes. A package dependency alone does not establish a call. Show what the operation reads, changes or releases and which events it handles.

Identify a step’s node by graph and entity name. Check all referenced nodes before saving a flow. Reject a graph change or restore that would remove a required node. A copy leaves the original flows alone. A compressed graph revision includes its vocabulary for later reading. Check the revisions of both the snapshot and the working graph before restoring.

A reader can focus on a named entity or an ID. A summary gives the matching relationships. A full read includes the complete container map so an editor can preserve unrelated groups when replacing it.

Attach notes and implementation links to the item they describe. Reject a different node under a step that still has notes or links. Agents may reply and edit their own words. Only the owner may change their feedback.

Publish a valid edit atomically. Reject stale revisions, ambiguous quotes and dangling references. A workflow must verify the selected graph and ontology, the submitted overview order and a Goal citation. Check the source and code links for each flow that visits the graph. Replay all its saved scenarios. Reject missing, repeated or unrelated outcomes. Block simulation on stale procedure evidence.

Track a declaration by identity and a line range by its unique opening line. Compare the selected content after a move. Return one result per link in order. A missing file affects only its own links. If a readable file fails to parse, report its declarations as unavailable. Still compare the file and any readable ranges.

## No requirements

The owner decides whether an interpretation is faithful. A source link alone cannot establish a requirement. The caller chooses whether to apply a workflow result.