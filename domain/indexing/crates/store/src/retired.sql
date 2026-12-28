CREATE TABLE called(
    by integer not null references symbol(id),
    line integer not null,
    name text not null
) strict;

CREATE TABLE meaning(
    text blob primary key,
    model text not null,
    vector blob not null
) strict;

CREATE TABLE origin(name text primary key, value text not null) strict;

CREATE TABLE stamp(text text not null) strict;

CREATE TABLE symbol(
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

CREATE TABLE symbol(
    id integer primary key,
    file integer not null references file(id),
    parent integer,
    kind text not null,
    name text not null,
    says text not null,
    first integer not null,
    last integer not null,
    public integer not null,
    test integer not null,
    given integer not null,
    text blob
) strict;

CREATE TABLE symbol(
    id integer primary key,
    file integer not null references file(id),
    parent integer,
    kind text not null,
    name text not null,
    says text not null,
    first integer not null,
    last integer not null,
    public integer not null,
    test integer not null,
    text blob
) strict;

CREATE TABLE usage(
    by integer not null references declaration(id),
    line integer not null,
    name text not null,
    declaration integer,
    file integer,
    package text,
    library text
) strict;

CREATE TABLE used(
    by integer not null references symbol(id),
    line integer not null,
    name text not null,
    symbol integer,
    file integer,
    package text,
    library text
) strict;

CREATE TABLE used(
    by integer not null references symbol(id),
    line integer not null,
    name text not null,
    symbol integer,
    file integer,
    package text
) strict;

CREATE VIRTUAL TABLE word using fts5(text, content='', tokenize='porter unicode61 tokenchars _');

CREATE VIRTUAL TABLE word using fts5(text, content='', tokenize='unicode61 tokenchars _');

CREATE TABLE note(
    id integer primary key,
    path text not null,
    symbol text not null,
    author text not null,
    text text not null
) strict;
