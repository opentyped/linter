-- Disposable state in .stopslop/local/stopslop.db. Project knowledge lives in Git.
PRAGMA foreign_keys = ON;

-- [workflows]
CREATE TABLE IF NOT EXISTS workflow_run (
    id         TEXT PRIMARY KEY,
    workflow   TEXT NOT NULL,
    request    TEXT NOT NULL,
    definition TEXT NOT NULL CHECK (json_valid(definition)),
    baseline   TEXT NOT NULL,
    status     TEXT NOT NULL,
    started_at INTEGER NOT NULL,
    ended_at   INTEGER
) STRICT;

CREATE TABLE IF NOT EXISTS workflow_stage (
    id       INTEGER PRIMARY KEY,
    run_id   TEXT NOT NULL REFERENCES workflow_run(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    name     TEXT NOT NULL,
    baseline TEXT NOT NULL,
    snapshot TEXT,
    status   TEXT NOT NULL,
    UNIQUE (run_id, position)
) STRICT;

CREATE TABLE IF NOT EXISTS workflow_assignment (
    id       TEXT PRIMARY KEY,
    stage_id INTEGER NOT NULL REFERENCES workflow_stage(id) ON DELETE CASCADE,
    name     TEXT NOT NULL,
    role     TEXT NOT NULL CHECK (role IN ('group', 'coordinator')),
    agent    TEXT,
    status   TEXT NOT NULL,
    snapshot TEXT,
    selected TEXT,
    integrated INTEGER NOT NULL DEFAULT 0 CHECK (integrated >= 0),
    UNIQUE (stage_id, name)
) STRICT;

CREATE UNIQUE INDEX IF NOT EXISTS workflow_stage_coordinator
    ON workflow_assignment (stage_id) WHERE role = 'coordinator';

-- A claim can outlive its checkout. Keep the delegate's Markdown per task occurrence.
CREATE TABLE IF NOT EXISTS workflow_instruction (
    assignment_id TEXT NOT NULL REFERENCES workflow_assignment(id) ON DELETE CASCADE,
    position      INTEGER NOT NULL CHECK (position >= 1),
    markdown      TEXT NOT NULL,
    PRIMARY KEY (assignment_id, position)
) STRICT;

CREATE TABLE IF NOT EXISTS workflow_submission (
    id            INTEGER PRIMARY KEY,
    assignment_id TEXT NOT NULL REFERENCES workflow_assignment(id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    at            INTEGER NOT NULL,
    verdict       TEXT NOT NULL CHECK (verdict IN ('passed', 'rejected', 'blocked')),
    verification  TEXT NOT NULL CHECK (json_valid(verification))
) STRICT;

CREATE INDEX IF NOT EXISTS workflow_submission_task
    ON workflow_submission (assignment_id, position, id);

CREATE TABLE IF NOT EXISTS workflow_output (
    id            INTEGER PRIMARY KEY,
    submission_id INTEGER NOT NULL REFERENCES workflow_submission(id) ON DELETE CASCADE,
    name          TEXT NOT NULL,
    kind          TEXT NOT NULL,
    object        TEXT NOT NULL,
    size          INTEGER NOT NULL CHECK (size >= 0),
    UNIQUE (submission_id, name)
) STRICT;

-- [logs]
CREATE TABLE IF NOT EXISTS log (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    at            INTEGER NOT NULL,
    level         TEXT NOT NULL,
    target        TEXT NOT NULL,
    message       TEXT,
    fields        TEXT NOT NULL CHECK (json_valid(fields) AND json_type(fields) = 'object'),
    run_id        TEXT,
    assignment_id TEXT
) STRICT;

CREATE INDEX IF NOT EXISTS log_target ON log (target, id);
CREATE INDEX IF NOT EXISTS log_level ON log (level, id);
CREATE INDEX IF NOT EXISTS log_run ON log (run_id, id);
CREATE INDEX IF NOT EXISTS log_assignment ON log (assignment_id, id);

-- [index]
-- This section alone determines the disposable code index version.
CREATE TABLE IF NOT EXISTS code_file (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    language TEXT,
    test INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS code_declaration (
    id INTEGER PRIMARY KEY,
    file INTEGER NOT NULL REFERENCES code_file(id),
    parent INTEGER REFERENCES code_declaration(id),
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

CREATE INDEX IF NOT EXISTS code_declaration_name ON code_declaration (name);
CREATE INDEX IF NOT EXISTS code_declaration_file ON code_declaration (file);
CREATE INDEX IF NOT EXISTS code_declaration_parent ON code_declaration (parent);

CREATE TABLE IF NOT EXISTS code_reference (
    by INTEGER NOT NULL REFERENCES code_declaration(id),
    line INTEGER NOT NULL,
    name TEXT NOT NULL,
    declaration INTEGER REFERENCES code_declaration(id),
    file INTEGER REFERENCES code_file(id),
    external TEXT,
    library TEXT
) STRICT;

CREATE INDEX IF NOT EXISTS code_reference_by ON code_reference (by);
CREATE INDEX IF NOT EXISTS code_reference_declaration ON code_reference (declaration);
CREATE INDEX IF NOT EXISTS code_reference_file ON code_reference (file);

-- A mention names a symbol without a resolved target.
CREATE TABLE IF NOT EXISTS code_mention (
    by INTEGER NOT NULL REFERENCES code_declaration(id),
    line INTEGER NOT NULL,
    name TEXT NOT NULL,
    called INTEGER NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS code_mention_name ON code_mention (name);
CREATE INDEX IF NOT EXISTS code_mention_by ON code_mention (by);

CREATE TABLE IF NOT EXISTS code_fingerprint (
    text TEXT NOT NULL
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS code_posting USING fts5 (
    words,
    content = '',
    tokenize = 'porter unicode61 tokenchars _'
);

-- One pinned 256-dimensional model. A model change invalidates every cached vector.
CREATE TABLE IF NOT EXISTS embedding (
    digest  BLOB PRIMARY KEY CHECK (length(digest) = 32),
    content TEXT NOT NULL,
    vector  BLOB NOT NULL CHECK (length(vector) = 1024),
    sources TEXT NOT NULL CHECK (json_valid(sources) AND json_type(sources) = 'array')
) STRICT;
