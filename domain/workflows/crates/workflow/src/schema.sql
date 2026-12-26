-- Table creation and first import share a transaction. Only explicit seeding restores defaults.
CREATE TABLE workflow_definition (
    kind TEXT NOT NULL CHECK (kind IN ('skill', 'task', 'workflow')),
    id TEXT NOT NULL,
    content TEXT NOT NULL CHECK (json_valid(content) AND json_extract(content, '$.id') IS id),
    PRIMARY KEY (kind, id)
) STRICT;

CREATE TABLE workflow_run (
    id INTEGER PRIMARY KEY,
    content TEXT NOT NULL
) STRICT;
