-- What the code says. It can always be read again, and is when this file changes.

create table if not exists file(
    id integer primary key,
    path text not null unique,
    language text,
    test integer not null
) strict;

create table if not exists declaration(
    id integer primary key,
    file integer not null references file(id),
    parent integer references declaration(id),
    kind text not null,
    name text not null,
    -- The same in small letters: SQLite knows those of English alone.
    lowercase text not null,
    qualified text not null,
    signature text not null,
    first integer not null,
    last integer not null,
    -- Where it starts with the comments and attributes right above it.
    lead integer not null,
    test integer not null,
    implementing integer not null,
    entrypoint integer not null,
    digest blob
) strict;

create index if not exists declaration_name on declaration(name);

create index if not exists declaration_file on declaration(file);

create index if not exists declaration_parent on declaration(parent);

create table if not exists reference(
    by integer not null references declaration(id),
    line integer not null,
    name text not null,
    declaration integer references declaration(id),
    file integer references file(id),
    external text,
    library text
) strict;

create index if not exists reference_by on reference(by);

create index if not exists reference_declaration on reference(declaration);

create index if not exists reference_file on reference(file);

-- Where a name is written, and it is not known of what.
create table if not exists mention(
    by integer not null references declaration(id),
    line integer not null,
    name text not null,
    called integer not null
) strict;

create index if not exists mention_name on mention(name);

-- Deleting a declaration checks every foreign key that points to it.
create index if not exists mention_by on mention(by);

-- Which state of the code was read, as who read it tells it.
create table if not exists fingerprint(text text not null) strict;

-- The words of each declaration, as often as each counts.
create virtual table if not exists posting using fts5(words, content='', tokenize='porter unicode61 tokenchars _');

-- What somebody said, or took time to work out: it stays.

create table if not exists embedding(
    digest blob primary key,
    model text not null,
    vector blob not null
) strict;

create table if not exists note(
    id integer primary key,
    path text not null,
    symbol text not null,
    author text not null,
    text text not null
) strict;

create index if not exists note_path on note(path, symbol);
