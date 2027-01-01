---
template: requirements
directory: domain/indexing/crates/store
dependencies:
  files:
  - schema.sql
  directories:
  - domain/indexing/crates/store
reviewed:
  domain/indexing/crates/store: 598661cbdaf90f09
  schema.sql: e399f0eac1267fdf
---
# Project storage and search

## What it is given

Supply a project root for versioned resources or a database path for code. Publish a complete graph, fingerprint, declaration texts and unresolved mentions. Knowledge refresh takes the full catalog.

## What it gives back

**Files and declarations**

List files by path and declarations in source order. Prefer exact paths. Match qualified suffixes at component boundaries and `file:line` at declaration starts. Offer reusable targets and signatures on ambiguity.

**Relationships**

Separate resolved references crossing a subtree from possible mentions. Return each dependent at its shortest confirmed distance. Trace affected tests from changed declarations and whole-file users without depth limits. Include input tests.

**Search**

Rank case-insensitive name matches by exactness, usage and declaration order. Code search combines lexical and cosine ranks. Knowledge search returns the best passage per record with current metadata and `text` or `hybrid` mode.

**Reviews**

Return exact Markdown and a summary. Use the first heading as the title in lists and citations. For quotations, read the Markdown body alone without scanning linked directories. Changed paths and template violations independently make documents stale. Full-length revisions cover authored content and live evidence but exclude diagnostics.

**Activity**

Keep up to 5,000 public events. Only a locked UI record identifies the active server.

## Rules

**Storage**

Keep documents in `.stopslop/documents/`, templates in `.stopslop/templates/`, annotations in `.stopslop/annotations/` and designs in `.stopslop/kg/`. Read plain or gzip text without a database. Limit decoded resources to 64 MiB. Serialize writes, check the original bytes and replace atomically.

Import cached data only when `.stopslop/local/stopslop.db` is absent. If the cache is corrupt, leave the destination absent so a later import can retry. Reject linked or foreign databases. Publish code, relationships, postings, vectors and fingerprint atomically. Failure leaves the previous snapshot intact. Preserve workflow runs, their recorded instructions and logs.

**Shared vectors**

Share vectors by SHA-256 of exact input text until the last origin disappears. Require one finite 256-dimensional vector per input. Reconcile collections before filtering. Refresh catalog, documents and annotations together or roll back all three. Clustering counts shared text once and skips zero vectors.

**Evidence**

Store one 16-character review digest per linked file or directory. Hash each directory’s sorted Git-visible paths with their full file hashes. Renames, additions and deletions flag the linked directory once. A deleted path known to Git still finds the associated document. Reviewing `.` excludes `.stopslop/`. Explicit links can track other versioned resources. Reject a document linked to itself or a parent that includes it. Reject private `.stopslop/local/` paths, traversal, symlinks, Unix hard links, databases and files over 16 MiB.

**Documents**

A document’s path under `.stopslop/documents/` gives its ID. Show the same title in the document list and graph. Front matter records dependencies and review digests. The Goal template asks who benefits, what success looks like and when to invest. A use case covers one promised outcome. Deleting a template override restores the built-in. Replacements require the current revision. A missing revision returns `already_exists`. An outdated one returns `aborted`. Omitted link lists become empty. Changed links or evidence require a correction beyond whitespace. Appends preserve links, validate the combined body and reject stale documents with `stale_document` and the ID.

**Workflow documents**

Checked saves validate new or reassigned run links before publishing. Omitting the run preserves a document’s link and clears an annotation’s link.

**Annotations**

Each annotation filename is its numeric ID. Notes target fixed one-based lines, files or directories. Hide unavailable targets by default. Edits and deletions require the note revision. Moving or accepting a stale note also requires the destination `source_revision`. For lines, supply the whole-file digest.

## No requirements

Callers resolve IDs again after each snapshot and verify workflow assignments. Reviewers check concepts against code.
