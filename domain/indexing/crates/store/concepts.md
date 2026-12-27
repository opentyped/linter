# The store: concepts

The store is one file, `arch.db`. It holds the code of one repository as last read, the meanings of its texts, and
the notes on it, and it answers questions about all three.

## 1. The concepts

### Primitive values

| Name | What it is | Holds | Can be asked |
|---|---|---|---|
| `Path` | where a file is, from the root | `/`-separated text | — |
| `Directory` | a path and everything below it; the default is the root | a Path | `has(column)`: the path in it is that of a file in it, or is it, taken literally (`[a]` is itself) |
| `Language` | what a file is written in | a name | — |
| `Kind` | the sort of thing declared: file, module, class, impl, function, method, field, enum member, … (`graph::Kind`) | a name | `is_callable`, `is_member` (§5.1) |
| `Name` | what a declaration is called | text | in small letters, for **called so** |
| `Qualified` | its own name after the names of all that hold it, the file left out: `Wallet.save`; a file's is empty | text, worked out when the code is kept | ends with a name, where a name of it begins |
| `Line` | a line, counted from 1 (`position::Line`, the generic package's); kept as its number, read back from a row by `database::line`, beside `rows` and `row`, as Rust lets no crate but position's say how a SQL value is one | number | order, its text |
| `Lines` | the first and last line of something (`position::Lines`) | two Lines | `holds(lines)`, `count` |
| `Signature` | the one line that says a declaration | text | — |
| `Place` | where a declaration begins: `bank.py:12` | Path, Line | its text |
| `Fingerprint` | which state of the code was read, as who read it tells it: the index makes it of the files, the model and itself | text | `is_kept`, `keep` |
| `declaration::Id` | what a declaration is known by until the code is read again | the node's ordinal | order: of two in a file, the one declared first is the less |
| `declaration::Subtree` | a declaration and all it holds, at any depth | its Id | as a table of a query: `with`, `ids`, `has(column)` |
| `Pattern` | a name asked for in **called so** | text; with `*` the whole name must fit | — |
| `Selector` | a name asked for in **the one** | text | its readings (§5.5) |
| `embedding::Digest` | what a declaration's text is known by: the SHA-256 of it | a `hash::Sha256`, kept as its 32 bytes | equality, order |
| `Model` | the name of a model of meaning | text | equality |
| `Vector` | a meaning, as a model gives it | numbers | cosine distance, in `SQLite` |
| `Question` | what is asked in **about** | text, and the Encoder when there is one | its words (`search::Terms`) |
| `Ranking` | declarations, best first | Declarations | the place of each |
| `Author` | who writes notes | text | equality |
| `Anchor` | what a note is on: `bank.py:Wallet.save`, or the path alone | Path, Qualified | its text |

### Entities and relations

- **`File`** — a file of the code. Holds Path (its identity), Language when known, whether it is of tests.
- **`Declaration`** — something declared; a file is one too. Holds Id, Path, Kind, Name, Qualified, Signature,
  its own Lines (`body`), its Lines with what leads it, the comments and attributes right above it (`lines`, which
  the index shows its code on), test code. Asked: its Place, `holds(other)`: both in one file, its body around the
  other's, and the other declared after it; whether it can be called is asked of its Kind. What holds it, whether that
  implements something, and the Digest of its text are kept with it and asked only in queries.
- **`reference::Target`** — what a use is of, as it is given back: a Declaration, an External package
  (`requests`, graph's word), or the Library (`std`). A use of what is not known for certain (one of several, a
  file but not what in it, `import bank`, or unknown) is kept, and never given back (§5.2).
- **`Reference`** — a declaration's use of a Target, on a Line, as graph calls it. Holds who uses (`by`, a
  Declaration), Line, the name as written, Target. Asked, in the crate: `columns`, the columns of a row it is read
  from, in their order, and `read` of such a row.
- **`Mention`** — a name written by a declaration, and not known of what. As given back: who writes it (`by`, a
  Declaration) and the Line; as kept, also the Name and whether it is called there. Asked, in the crate:
  `columns` and `read`, as a Reference is.
- **`dependents::Dependent`** — what depends on a declaration: a Declaration, and by how many uses (`depth`).
- **`Note`** — what an Author wrote on an Anchor: Path, Qualified, Author, text; the order noted is its row's.
  It knows no Id, so it outlives every snapshot.
- **`Encoder`** (`embedding`) — the model of meaning, from outside: a Model (`name`) and `vectors(texts)`. It
  makes the vectors of the texts kept and of the question asked, so both are of one model.
- **`Document`** (at the root) — what search and embedding read of a declaration that has a text: its id, its title (its name
  with the one around it) and its text (its file's path, then its lines and the comments right above, less those
  of what is in it that has its own and of test code). `Document::all(graph, root)` makes them, reading the files
  through graph's `contents::read`; the index asks for them and hands them over in the Snapshot.

### The snapshot

- **`Snapshot`** — the code as read, given whole: its Fingerprint, the graph (files, declarations, references),
  the Documents and the mentions. It is kept as it is given:
  nothing in it is checked. The index makes the Fingerprint (`index::fingerprint::of`), asks `is_of` with it, and
  keeps by it.

### Collections and indexes

Each that the Store hands out holds the Database, and answers each question in one read of it; each that is kept
is replaced in the writing of `Store::keep`. Postings and Vectors, which only the Store asks, are reached on the
connection of a read or of that writing. `find_*` gives a list, empty when there is none; `get_*` gives one or
fails.

| Name | Finds what, by what | Asked |
|---|---|---|
| `Files` | File by Directory | `find_under(Directory)` by path; `replace(files)` |
| `Declarations` | Declaration by Name, Pattern, Selector, Path | `find_by_name(Pattern, max)`, `get_named(Selector)`, `find_outline(Path)`, `find_in_file(Path)`, `find_unused(Directory)`, `count`; `replace(graph)`; `CONTAINERS` (§5.1) |
| `References` | Reference by the Subtree of a Declaration | `find_of(Declaration)` (of it or what is in it, from outside it), `find_by(Declaration)` (by it or what is in it, of what is declared outside it, or in a package or the library); `replace(references)` |
| `Mentions` | Mention by Name | `find_of(Declaration)` (§4); `replace(mentions)` |
| `DigestMap` (`embedding`) | text and digest by declaration ID | `keep` writes the digests. `missing` returns distinct uncached texts in digest order. |
| `Postings` | the words of each declaration, as a full-text index (FTS5, porter stemming) | `rank(question, max)`; `replace(documents)` |
| `Vectors` (`embedding`) | the Vector of each Digest, by the Model that made it | `rank(Model, Vector, max)`; `update(Encoder?, DigestMap)` |
| `Notes` | Note by Path, Directory, Author | `add(Note)` (in place of what its author said there before), `find_under(Directory)` and `find_by_author(Author)` by path then as noted, `find_in_file(Path)` as noted, `forget(Author, Paths)` |

### The file

- **`Database`** — one file of tables, open: several read while one writes. Readers never wait; a writer waits for
  another at most a minute; a writing is all or nothing, and what a row refers to is checked when it is done; the
  last to close it leaves the one file and nothing beside it. Asked: `open(path)` (made when absent, in the form of
  the schema, and every connection knows sqlite-vec: `register_vectors`), `read` (in one transaction, so of one
  state of the file), `write`, `copy(to)`.
- **`local::inspect`** checks the directory, database, WAL, shared memory and rollback journal before
  opening project storage. A symlink returns `permission_denied`. Missing files are allowed so readers
  can report absence and writers can initialize storage.
- **`database::ownership`** checks the schema before changing journal mode or creating tables. An empty
  database is valid. An existing schema must contain a recognized project table with the expected key
  and required columns. This also accepts older projects and projects with only one subsystem initialized.
- **`database::failure`** maps SQLite errors to public error kinds and retains driver details for diagnostics.
- **`database::schema`** — the tables as `schema.sql` makes them; its form is a number taken from the SHA-256 of
  that text. When `is_current` is false, `remake` rebuilds the tables named in `INDEX` and `SURVIVORS`.
  The survivors (`embedding`, `note`) come back with the columns both forms have. For retired tables,
  `retired` checks the definition in `sqlite_schema` against earlier versions of `schema.sql`. All other
  tables stay in place regardless of their names.
- **`database::statement`** — what sea-query builds, run on a connection: `rows`, `row`, `run`, `fill`, `clear`; a
  value of a kind the store never gives `SQLite` is an error; and `line`, a Line read back from a column of a row.

### Following and ranking

- **`Dependents`** — what depends on declarations, over all the code: `find_of(Declaration, depth)`,
  `find_tests(Paths)`, `find_tests_mentioning(Paths)` (§4). It is recursive SQL over References, Declarations and
  Mentions, with each Dependent as its piece (§5.3).
- **`Fusion`** — rankings made one, with what is found in one file lifting each other. Holds each Declaration with
  its score, and each file's. Asked: `add(Ranking)`, `ranked()` (§5.4); `PLACES`, how many places of each
  ranking are fused (1000).

### The whole

- **`local::is_internal`** identifies the project database, SQLite sidecars, workflow lock and numbered
  proposal drafts. Indexing and package evidence skip these files. Direct document links return
  `invalid_argument` with reason `internal_file`.
- **`Store`** — the file `arch.db` (`Store::FILE`, which who keeps it asks for to find it and to leave it out of
  the code). Holds the Database. Asked: `open`, `copy`, `is_of(Fingerprint)`, `keep(Snapshot, Encoder?)`,
  `about(question, Encoder?, max)`, and the collections that are read: `files`, `declarations`, `references`,
  `mentions`, `dependents`, `notes`.

## 2. How the smaller make the larger

```
Store
├── Database ── path, ownership, failure, schema, statement
├── Notes ── Note ── Anchor (Path, Qualified), Author
├── Fingerprint
├── Files ── File ── Path, Language
├── Declarations ── Declaration ── Id, Kind, Name, Qualified, Signature, Lines (body, lines), Place
├── DigestMap ── Digest
├── References ── Reference ── Declaration, Line, Target ── Subtree
├── Mentions ── Mention ── Declaration, Line
├── Dependents ── Dependent ── Subtree
├── Postings ── Terms ── Document
├── Vectors ── DigestMap ── Digest
└── Fusion ── Ranking
given: Snapshot (Fingerprint, graph, documents, mentions), Encoder, Question, Pattern, Selector, Directory
```

## 3. The order

| Layer | Concepts | Needs |
|---|---|---|
| 0 `database` | Database, path, ownership, failure, schema, statement | nothing of the store |
| 1 values | Id, Line, Lines, Directory, the kinds a query asks for (`declaration::is_kind`) | nothing |
| 2 entities | File, Declaration, Subtree, Target, Reference, Mention, Dependent, Fingerprint | 0, 1 |
| 3 collections of code | Files, Declarations, References, Mentions, Dependents | 0, 1, 2 — each its own table, joined with others in its queries |
| 4 search | Document, Terms, Postings, Fusion | 0, 1, 2 |
| 5 embedding | Encoder, Digest, DigestMap, Vectors | 0, 1, 2, and the Document |
| 6 the root | Snapshot, Note, Notes, Store | 0 to 5 |

**Modules.** Layer 0 is `database` (`database.rs` and its submodules in `database/`). The schema lives
in `src/schema.sql`. Layers 1 to 3 are `code`, layer 4 is `search`, which needs `code` and not the
other way round, and layer 5 is `embedding`, which needs `code` and the Document. The root holds the Document
(`document.rs`), which search, embedding and the Snapshot all read, so it is part of none of them; and Snapshot,
Note, Notes and Store; Snapshot needs the Fingerprint of `code` and the Document, which is why it is not in `code`; Notes needs `code` for the Directory, and Store needs all.
Outside the crate a Declaration's Id is `store::declaration::Id`, a use's Target `store::reference::Target`, and a
step of a reach `store::dependents::Dependent`; the rest is at the top, `store::Declaration` and so on.
No collection knows the Store or the Snapshot: the Store gives each the Database or a connection, and the parts
of the Snapshot they keep. None of these comes back to itself.

Where two seemed to need each other, a value stands between them, and only the higher one knows it:

- A Declaration and its holder: the holder is an id kept with it, and Qualified a text worked out when kept.
- Uses and declarations ("in it", "most used"): References take a Subtree; Declarations count uses in a query.
- Notes and declarations: a note is on an Anchor, not on an Id.
- Declarations and digests: `code` knows no Digest. The declarations are kept first, and embedding's DigestMap then
  writes each one's digest into its column, which only embedding reads: Vectors join a declaration to its vector
  by it.
- Remaking and notes: the schema names the tables that survive it, and copies the columns both forms share.

## 4. The main flows

```
Store.open(path):
    database = Database.open(path)                         -- made when absent; wal, foreign keys, a minute's wait
    if not schema.is_current (read without waiting):
        with database.write():                             -- of several, one remakes; the others find it done
            if not schema.is_current: schema.remake        -- survivors kept by shared columns; code gone

Store.keep(snapshot, encoder?):
    digests = DigestMap(snapshot.documents)
    with database.write():                                 -- all or nothing; the encoder is asked inside it
        files, declarations (with qualified) .replace(the snapshot's)
        digests.keep()                                     -- into the declarations' column
        references, mentions, postings .replace(the snapshot's)
        vectors.update(encoder, digests)
        snapshot.fingerprint.keep()

Vectors.update(encoder, digests):
    drop vectors no declaration references
    if no encoder: return
    drop vectors from other models
    encode missing texts once per digest
    reject a different number of vectors before storing the results

is of (fingerprint):   fingerprint is kept               -- none before the first keeping

the one (selector):                                        -- Declarations.get_named, two queries in one read
    a file whose path is the whole selector → it
    (path, own) = split at the last `:`, or ("", selector)
    candidates, in one query, as declared, never files or impls, in path when there is one:
        own is digits → those beginning on that line
        else → those called own, or called its last part after a `.`
        and if own has a `.`: whose Qualified is own, or ends in `.own`
    none → "`x` is nothing that is declared here"; one → it; more → "`x` is several: ask for one by its line" with
    each Place and Signature

called so (pattern, max):                                  -- Declarations.find_by_name
    the name in small letters fits the pattern (a part of it, or the whole with `*`), never impls;
    called just so first, then the most uses of it, then as declared; the first max

in a file (path):       declarations.find_outline: as declared, no file, field or enum member
all in a file (path):   declarations.find_in_file: as declared, the file first
how many:               declarations.count, files counted
files under (dir):      files.find_under(dir), by path

uses of (d):   with d's subtree: the references whose target is in it and whose user is not, by user then line;
               one per user, name and line
uses by (d):   with d's subtree: the references whose user is in it and whose target is a declaration not in it,
               or, of none, a package or the library

maybe uses (d):                                            -- Mentions.find_of, in one read
    if d is a file: none
    mentions of d.name, not by d itself, by who
    if d is callable and some are called: only those

unused (dir):
    as declared, in files under dir that are not of tests: what is not of a kind left out (§5.1), not test code,
    not there as its holder implements something,
    and that no use of anything called the same has a user other than itself,
    and that no mention of its name has a writer other than itself

reach (d, depth):                                          -- Dependents.find_of, recursive SQL
    reached = d's subtree at 0
            ∪ users of what is reached, at its depth + 1, while that depth < depth
            ∪ holders of what is reached (§5.3), at the same depth
    give each once at its least depth, not in d's subtree, by depth then as declared

tests of (paths):                                          -- Dependents.find_tests
    reached = all declared in the files at paths ∪ who uses one of those files as a whole (`import bank`)
            ∪ users of what is reached ∪ holders of what is reached
    give the paths of the files of what is reached that is test code or in a file of tests, once each, by path
tests of (paths), by mentions too:                         -- Dependents.find_tests_mentioning
    the same, where also who mentions a function or a method that is reached, calling it by its name alone, is
    reached

about (question, encoder?, max):
    vector = encoder.vectors([question]) if encoder           -- before the read: the model takes its time
    in one read:
        fusion.add(postings.rank(question, Fusion::PLACES))
        if vector: fusion.add(vectors.rank(encoder.name, vector, Fusion::PLACES))
    give fusion.ranked() without files and impls, the first max

notes:   find_under(dir) and find_by_author(author) by path then as noted; find_in_file(path) as noted
note:    add(note): what its author said on the same anchor goes, and it comes
forget:  forget(author, paths): all the author said on those files
copy:    write a snapshot with VACUUM INTO to a temporary file beside the destination
         publish only after success, refusing any existing destination
```

## 5. Where the cases differ

**5.1 `Kind`.** Each question leaves out kinds by what a kind is. That it can be called (function, method) and that
it is a member (field, enum member) the kind says itself, as lang's `Kind::is_callable` and `Kind::is_member`;
that it is shown by what is in it (file, impl) is the store's own rule, `Declarations::CONTAINERS`. A query asks for
whether a declaration is of the kinds of such a predicate by `declaration::is_kind`, which goes through every
kind there is (strum's list of them), so no list of kinds is written twice. `find_unused` leaves out the containers, modules and members. A kind
that is none of these is ordinary.

| Kind | called so | the one | in a file | may be unused | in reach | about |
|---|---|---|---|---|---|---|
| file | by its name | by path only | no | no | — | no |
| impl | no | no | yes | no | — | no |
| module | yes | yes | yes | no | — | yes |
| function, method (*callable*) | yes | yes | yes | yes | what is reached in it reaches it; calls by name reach it, for tests | yes |
| field, enum member (*member*) | yes | yes | no | no | reaching it reaches its holder | yes |
| ordinary | yes | yes | yes | yes | — | yes |

**5.2 `Target`** of a use, as read from its row: the declaration it is of when that is certain, else the package,
else the library. A row of none of these is never read: no question gives it back.

| What a use is of | in uses of | in uses by | counts for unused |
|---|---|---|---|
| Declaration | when in it, from outside | when outside | when it is the declaration or a namesake of it |
| External (`requests`) | no | yes | no |
| Library (`std`) | no | yes | no |
| not known for certain (several, a file but not what in it, unknown) | no | no | no |

A use of a file and not of what in it is kept with its file, and counts for the tests of that file.

**5.3 Dependents** — who depends on what is reached, as `Dependents` follows it. *Users*: who uses what is reached,
certainly. *Holders*: the holder of a member that is reached, and the function or method that holds what is
reached. *Mentioners*: who calls, by its name alone, a function or a method that is reached; only for the tests
by mentions too.

**5.4 Rankings** of `about`. *Words*: the question cut by `search::Terms` (a document's: its title three times, then its
text), each word quoted and any of them enough (`OR` and `NOT` are words), ranked by FTS5's bm25 over each declaration's
words, the first 1000. *Meaning*: the cosine distance of the question's vector to those the same Model made, nearest
first, the first 1000. Fusion: a declaration's score is Σ over rankings of 1 / (K + its place there), places from 0, K =
20; each file's is Σ over rankings of 1 / (K + how many files came first in that ranking); the final score is the
declaration's and its file's; `ranked` orders by it, then by Id.

**5.5 Answers.** The one: a Declaration, or an error that says it is nothing or several. Everything else that can
fail (the file cannot be read or written, another writer kept it a minute) is an error with its cause.

## Decided

- The snapshot is kept as it is given. The design checked it (one file declaration first, holders by lines, bodies
  that never cross) and refused a malformed one; nothing asked for that, and today's store never refused one, so it
  does not. A Subtree is therefore a recursive table of what holds what, not a range of Ids.
- An Id is the node's ordinal in the snapshot, and stale Ids are not told apart: nobody asks by an Id, and the
  requirement to was taken out.
- The encoder is asked inside the writing, as before: a keeper waits for the model while it holds the lock.
- The words are ranked by `SQLite`'s FTS5 with its porter stemmer, and fused with K = 20 and a lift by the first
  places of each file, as before; the design's BM25 by hand, Snowball, k = 60 and lift of 0.1 would have given
  other answers.
- Unused is as before: a namesake's use or a mention counts when its user or writer is anything but the
  declaration itself, not anything outside its subtree.
- There is no `Code` beside the Store: it would only have handed out the collections, and the Store already holds
  the Database and keeps the snapshot. There is no view of the store at one moment beside it: each question is
  asked in one read, a transaction of the connection under its lock, and so of one state of the file, however
  many statements it takes.
- What a declaration's text is known by is a column of the declaration, not a table of texts. It is embedding's: a
  `DigestMap` writes it, by one update of each declaration that has a text once all are kept, so that `code` needs
  nothing of embedding, which needs `code`; that is one more statement per text than writing it with the row. A
  `DigestMap` borrows document text so vector updates reuse the digests calculated for declarations.
- Pattern, Selector, Name, Path, Language, Author and Anchor are text: each is asked in one place, and that place
  says how it is read.
- The note's qualified name stays in the column `symbol`, so that notes of older files come along. The table of
  vectors is `embedding`, keyed by `digest`; those kept as `meaning` before are made again once.
- The question is compared only with vectors of the encoder's own model.
- `Snapshot` carries the fingerprint with the code, so `keep` takes what was read and the encoder, and no more.
  It is at the root, not in `code`: it carries the Documents, which are at the root too. The Fingerprint is one type for the index and the store: the store's,
  which the index makes of the files, the model and itself (`index::fingerprint::of`); the index has no type of
  its own for it.
- One thing has one word across graph, store and index: a use is a `Reference`, as graph keeps it, and a package
  from outside is `External`, as graph's `Target::External`. Who uses and who writes a name stay `by`, the store's column,
  where graph says `from`: `from` is a word of SQL, and the tables would have to quote it.
- Where a type is only a part of another (a declaration's Id and Subtree, a use's Target, a step of a reach), it is
  declared in the file of the other and read through its module: `declaration::Id`, `declaration::Subtree`,
  `reference::Target`, `dependents::Dependent`. The owner is at the top as well (`store::Declaration`), which is where
  other crates take it from. The
  tree of arch.spec allows Rust files one directory below `src` at most, so none has a file of its own below its
  owner's; for the same reason `schema.sql` is at the root of `src`, beside the module `database` that reads it.
- A Declaration keeps its lines with what leads it, `lines`: from the line its comments and attributes right above
  it start on, which the requirements leave out, to its last; its own are its `body`. The index, the one reader of
  the first, shows a declaration's code on them; a lone `lead` line beside its own `lines` would make four
  fields of lang's Declaration again (twins).
- A use of what is not known for certain is kept as graph gives it, as a use of a file but not of what in it counts
  for the tests of that file; it is no Target. **Uses by** may leave out what is not certain, and does, in its query:
  the index's callees, its one user, dropped it.
- A row is read by the columns its entity says beside its `read` (`Declaration::columns`, `File::COLUMNS`,
  `Reference::columns`, `Mention::columns`, `Note::COLUMNS`), so a query and a read cannot drift apart. A
  Dependent's depth is the least of a group, worked out in the query of `Dependents`, beside which it is declared.
