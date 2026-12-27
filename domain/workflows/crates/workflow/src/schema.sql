-- Table creation and first import share a transaction. Only explicit seeding restores defaults.
CREATE TABLE IF NOT EXISTS workflow_definition (
    kind TEXT NOT NULL CHECK (kind IN ('skill', 'task', 'workflow')),
    id TEXT NOT NULL,
    content TEXT NOT NULL CHECK (json_valid(content) AND json_extract(content, '$.id') IS id),
    PRIMARY KEY (kind, id)
) STRICT;

CREATE TABLE IF NOT EXISTS workflow_run (
    id INTEGER PRIMARY KEY,
    content TEXT NOT NULL
) STRICT;

-- Derived from the frozen snapshot. Older clients update only workflow_run.
CREATE TABLE IF NOT EXISTS workflow_progress (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    status TEXT NOT NULL
) STRICT;

CREATE TRIGGER IF NOT EXISTS workflow_changed AFTER UPDATE ON workflow_run
BEGIN
    DELETE FROM workflow_progress WHERE id = OLD.id OR id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS workflow_removed AFTER DELETE ON workflow_run
BEGIN
    DELETE FROM workflow_progress WHERE id = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS workflow_inserted AFTER INSERT ON workflow_run
BEGIN
    DELETE FROM workflow_progress WHERE id = NEW.id;
END;
