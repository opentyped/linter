-- Stopslop project database. Run the whole file on an empty SQLite database with FTS5.
-- The application installs the named sections separately, as each feature is used.

-- [architecture]
CREATE TABLE IF NOT EXISTS architecture_state (
    path TEXT PRIMARY KEY NOT NULL,
    content TEXT NOT NULL
) STRICT;

-- [templates]
CREATE TABLE IF NOT EXISTS docs_templates (
    id TEXT PRIMARY KEY,
    content TEXT NOT NULL CHECK (json_valid(content) AND json_extract(content, '$.id') IS id)
) STRICT;

-- [documents]
-- hashes contains the reviewed paths, directories and file digests.
-- Run documents have no sources. Their hashes JSON holds a small workflow preview.
CREATE TABLE IF NOT EXISTS docs_documents (
    id TEXT PRIMARY KEY,
    template TEXT NOT NULL,
    body TEXT NOT NULL,
    hashes TEXT NOT NULL,
    generation INTEGER NOT NULL,
    workflow_id INTEGER REFERENCES workflow_run(id) ON DELETE SET NULL
) STRICT;

CREATE INDEX IF NOT EXISTS docs_workflow ON docs_documents (workflow_id, id);

-- Ordinary saves, including older clients, always replace the template.
CREATE TRIGGER IF NOT EXISTS protect_workflow_document
BEFORE UPDATE OF template ON docs_documents
WHEN OLD.template = 'workflow' AND json_type(OLD.hashes, '$.workflow') = 'object'
BEGIN
    SELECT RAISE(ABORT, 'Use the workflow runner to update a run document');
END;

-- [runs]
-- A run keeps its frozen instructions even after a catalog edit.
CREATE TABLE IF NOT EXISTS workflow_run (
    id INTEGER PRIMARY KEY,
    content TEXT NOT NULL
) STRICT;

-- [workflows]
-- The catalog shares a namespace per kind. A task and a skill can have the same id.
CREATE TABLE IF NOT EXISTS workflow_definition (
    kind TEXT NOT NULL CHECK (kind IN ('skill', 'task', 'workflow')),
    id TEXT NOT NULL,
    content TEXT NOT NULL CHECK (json_valid(content) AND json_extract(content, '$.id') IS id),
    PRIMARY KEY (kind, id)
) STRICT;

-- Summaries are derived from runs. Older clients write only workflow_run.
CREATE TABLE IF NOT EXISTS workflow_progress (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    status TEXT NOT NULL
) STRICT;

CREATE TRIGGER IF NOT EXISTS workflow_inserted AFTER INSERT ON workflow_run
BEGIN
    DELETE FROM workflow_progress WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS workflow_changed AFTER UPDATE ON workflow_run
BEGIN
    DELETE FROM workflow_progress WHERE id = OLD.id OR id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS workflow_removed AFTER DELETE ON workflow_run
BEGIN
    DELETE FROM workflow_progress WHERE id = OLD.id;
END;

-- [annotations]
-- The digest covers inclusive lines, the file bytes or the visible files under a directory.
-- Whole targets use 1 for both line columns to support databases created before scope.
-- Paths survive file deletion and index rebuilds so a stale note can be reviewed.
CREATE TABLE IF NOT EXISTS annotation (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subject TEXT NOT NULL CHECK (length(subject) BETWEEN 1 AND 80),
    note TEXT NOT NULL CHECK (length(note) BETWEEN 1 AND 4000),
    path TEXT NOT NULL,
    scope TEXT NOT NULL DEFAULT 'lines' CHECK (scope IN ('lines', 'file', 'directory')),
    start_line INTEGER NOT NULL CHECK (start_line >= 1),
    end_line INTEGER NOT NULL CHECK (end_line >= start_line),
    digest TEXT NOT NULL CHECK (length(digest) = 64),
    generation INTEGER NOT NULL CHECK (generation > 0),
    workflow_id INTEGER REFERENCES workflow_run(id) ON DELETE SET NULL
) STRICT;

CREATE INDEX IF NOT EXISTS annotation_path ON annotation (path, start_line);
CREATE INDEX IF NOT EXISTS annotation_subject ON annotation (subject);
CREATE INDEX IF NOT EXISTS annotation_workflow ON annotation (workflow_id);

-- A line-only client validates just the first line of a file or directory note.
-- Writers that verified the whole target release this guard inside their transaction.
CREATE TRIGGER IF NOT EXISTS protect_annotation_edit
BEFORE UPDATE OF generation ON annotation WHEN OLD.scope <> 'lines'
BEGIN
    SELECT RAISE(ABORT, 'Update Stopslop to edit file and directory notes');
END;

CREATE TRIGGER IF NOT EXISTS protect_annotation_delete
BEFORE DELETE ON annotation WHEN OLD.scope <> 'lines'
BEGIN
    SELECT RAISE(ABORT, 'Update Stopslop to delete file and directory notes');
END;

-- [logs]
-- Public operation names and outcomes only. The cursor survives retention and reindexing.
CREATE TABLE IF NOT EXISTS activity_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_ms INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    origin TEXT NOT NULL CHECK (origin IN ('cli', 'mcp', 'ui')),
    operation TEXT NOT NULL,
    workflow_id INTEGER,
    position INTEGER,
    error_kind TEXT
) STRICT;

-- [index]
-- This section alone determines the disposable code index version.
CREATE TABLE IF NOT EXISTS file (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    language TEXT,
    test INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS declaration (
    id INTEGER PRIMARY KEY,
    file INTEGER NOT NULL REFERENCES file(id),
    parent INTEGER REFERENCES declaration(id),
    kind TEXT NOT NULL,
    name TEXT NOT NULL,
    lowercase TEXT NOT NULL,
    qualified TEXT NOT NULL,
    signature TEXT NOT NULL,
    first INTEGER NOT NULL,
    last INTEGER NOT NULL,
    -- First line including the preceding comments and attributes.
    lead INTEGER NOT NULL,
    test INTEGER NOT NULL,
    implementing INTEGER NOT NULL,
    entrypoint INTEGER NOT NULL,
    -- Named selector for declarations sharing a first line and file-local impl ordinals.
    selector TEXT,
    -- Inclusive end of the syntax subtree in declaration order, and the resolved type owner.
    subtree_end INTEGER NOT NULL,
    owner INTEGER,
    digest BLOB
) STRICT;

CREATE INDEX IF NOT EXISTS declaration_name ON declaration (name);
CREATE INDEX IF NOT EXISTS declaration_file ON declaration (file);
CREATE INDEX IF NOT EXISTS declaration_parent ON declaration (parent);

CREATE TABLE IF NOT EXISTS reference (
    by INTEGER NOT NULL REFERENCES declaration(id),
    line INTEGER NOT NULL,
    name TEXT NOT NULL,
    declaration INTEGER REFERENCES declaration(id),
    file INTEGER REFERENCES file(id),
    external TEXT,
    library TEXT
) STRICT;

CREATE INDEX IF NOT EXISTS reference_by ON reference (by);
CREATE INDEX IF NOT EXISTS reference_declaration ON reference (declaration);
CREATE INDEX IF NOT EXISTS reference_file ON reference (file);

-- A mention names a symbol without a resolved target.
CREATE TABLE IF NOT EXISTS mention (
    by INTEGER NOT NULL REFERENCES declaration(id),
    line INTEGER NOT NULL,
    name TEXT NOT NULL,
    called INTEGER NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS mention_name ON mention (name);
CREATE INDEX IF NOT EXISTS mention_by ON mention (by);

CREATE TABLE IF NOT EXISTS fingerprint (
    text TEXT NOT NULL
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS posting USING fts5 (
    words,
    content = '',
    tokenize = 'porter unicode61 tokenchars _'
);

-- The index preserves cached embeddings across a rebuild.
CREATE TABLE IF NOT EXISTS embedding (
    digest BLOB PRIMARY KEY,
    model TEXT NOT NULL,
    vector BLOB NOT NULL
) STRICT;
