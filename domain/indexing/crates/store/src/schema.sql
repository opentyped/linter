-- What the code says. It can always be read again, and is when this file changes.

create table if not exists file(
    id integer primary key,
    path text not null unique,
    language text,
    test integer not null
) strict;

create table if not exists symbol(
    id integer primary key,
    file integer not null references file(id),
    parent integer,
    kind text not null,
    name text not null,
    -- The same in small letters: SQLite knows those of English alone.
    lower text not null,
    says text not null,
    first integer not null,
    last integer not null,
    public integer not null,
    test integer not null,
    given integer not null,
    text blob
) strict;

create index if not exists symbol_name on symbol(name);

create index if not exists symbol_file on symbol(file);

create table if not exists used(
    by integer not null references symbol(id),
    line integer not null,
    name text not null,
    symbol integer,
    file integer,
    package text,
    library text
) strict;

create index if not exists used_by on used(by);

create index if not exists used_symbol on used(symbol);

create index if not exists used_file on used(file);

-- Where a name is written, and it is not known of what.
create table if not exists mention(
    by integer not null references symbol(id),
    line integer not null,
    name text not null,
    called integer not null
) strict;

create index if not exists mention_name on mention(name);

-- What the code was read as, as who gave it says.
create table if not exists stamp(text text not null) strict;

create virtual table if not exists word using fts5(text, content='', tokenize='porter unicode61 tokenchars _');

-- What somebody said, or took time to work out: it stays.

create table if not exists meaning(
    text blob primary key,
    model text not null,
    vector blob not null
) strict;

create table if not exists note(
    id integer primary key,
    path text not null,
    symbol text not null,
    author text not null,
    text text not null,
    at integer not null default (unixepoch())
) strict;

create index if not exists note_at on note(path, symbol);
