# The store: concepts

The store is one file, `arch.db`. It holds the code of one repository as last read, the meanings of its texts, and
the notes on it, and it answers questions about all three.

## 1. The concepts

### Primitive values

| Name | What it is | Holds | Can be asked |
|---|---|---|---|
| `Path` | where a file is, from the root | `/`-separated text | its segments, its last segment |
| `Directory` | a path and everything below it; empty is the root | a Path | `holds(Path)`: a whole-segment prefix, taken literally (`[a]` is itself) |
| `Language` | what a file is written in | a name | equality |
| `Kind` | the sort of thing declared: file, module, class, impl, function, method, field, enum member, … | a name | its traits (§5.1) |
| `Name` | what a declaration is called | text | `folded()`, by Unicode case folding |
| `Qualified` | its own name after the names of all that hold it, the file left out: `Wallet.save`; a file's is empty | Names | `ends_with(text)`: the text begins where one of its Names begins |
| `Line` | a line, counted from 1 | number | order |
| `Span` | the first and last line of something | two Lines | `around(Span)` |
| `Signature` | the one line that says a declaration | text | — |
| `Place` | where a declaration begins: `bank.py:12` | Path, Line | its text |
| `Stamp` | the reader's word for which state of the code it read | text | equality |
| `Epoch` | one keeping of code, unique among all keepings: 128 random bits | bits | equality |
| `Id` | what a declaration is known by until the code is read again | Epoch, ordinal | `is_of(Epoch)`; ordinals are the order *as declared* |
| `Extent` | a declaration and all it holds | its Id, the last Id it holds | `has(Id)` |
| `Pattern` | a name asked for in **called so** | text, whether it has `*` | `fits(Name)` |
| `Selector` | a name asked for in **the one** | text | `readings()` (§5.5) |
| `Word` | a word, case-folded and stemmed (Snowball English) | text | `split(text)`: runs of letters and digits, also split where lower turns to upper |
| `Words` | words with how often each counts | Word → count | count of a Word, total; `of(text)` splits, folds and stems |
| `Digest` | what a text is known by: the SHA-256 of it | bytes | equality |
| `Model` | the name of a model of meaning | text | equality |
| `Vector` | a meaning, as a model gives it | numbers | `cosine(Vector)` |
| `Question` | what is asked in **about** | Words of its text; a Model and a Vector by it when there is a model | — |
| `Ranking` | Ids, best first | Ids | rank of an Id, from 1 |
| `Author` | who writes notes | text | equality |
| `Anchor` | what a note is on: `bank.py:Wallet.save`, or the path alone | Path, Qualified | its text |

### Entities and relations

- **`File`** — a file of the repository. It alone answers for what language a file is in and whether it is of
  tests. Holds Path (its identity), Language when known, tests.
- **`Declaration`** — something declared; a file is one too. It alone answers for what was declared, where and as
  what. Holds Id (identity), Path, Kind, Name, Qualified, Signature, Span, test code, implementing (what holds it
  implements something), holder (an Id, none for a file), Extent. Asked: its Place, its kind's traits.
- **`Target`** — what a use is of: a Declaration's Id, a Package (`requests`), the Library (`std`), or Unresolved
  (§5.2). Asked: `is_certain`, `is_outside(Extent)`.
- **`Use`** — a declaration's dependence on a Target, on a line. It alone answers for who depends on what. Holds
  user (Id), Line, the name as written, Target. Asked: `writes(Name)` (the last identifier written is the name).
- **`Mention`** — a name written by a declaration, and not known of what. Holds by (Id), Line, Name, called.
- **`Text`** — the text of a declaration. Holds Digest (identity) and the text. Two declarations with one text have
  one Text.
- **`Meaning`** — a Model's Vector for a Text. Identity: Model and Digest.
- **`Note`** — what an Author wrote on an Anchor. It alone answers for what was noted. Holds a sequence number
  (identity; the order noted), Anchor, Author, text. It knows no Id, so it outlives every reading.
- **`Embedder`** — the model of meaning, from outside: a Model and `vectors(texts)`, which may fail.

### The reading

- **`Reading`** — the code as read, given whole. It alone answers whether what was read is well-formed. Holds the
  Stamp, the Files, and in order as declared: declarations (holder by position), their Words and Texts, uses and
  mentions (who by position). Asked: `problems()`; `declarations(Epoch)`, `uses(Epoch)`, `mentions(Epoch)`, which
  give the entities with Ids of that Epoch; `words(i)`; `digests()`; `texts(Digests)`.

### Collections and indexes

Each is read from a view of the Database (a Snapshot or a Transaction) and written through a Transaction; none needs
another collection. `find_*` gives a list, empty when there is none; `get_*` gives one or fails. Each collection of
code is asked `replace(t, rows)`: what it held goes, the rows come.

| Name | Finds what, by what | Asked |
|---|---|---|
| `Files` | File by Path | `get(Path)`, `has(Path)`, `find_under(Directory)` by path |
| `Declarations` | Declaration by Id, Name, Qualified suffix, Path and Line | `get(Id)`, `get_file(Path)`, `find_in(Path)` (all of the file, as declared), `find_called(Pattern)`, `find_named(Name, Path?)` (equal as written), `find_ending(text, Path?)`, `find_at(Path, Line)` (beginning there), `find_enclosing(Id)` (all that hold it, nearest first), `count` |
| `Uses` | Use by Target and by user | `find_into(Extent)` (certain, of anything in it), `find_of(Id)` (certain, of it alone), `find_from(Extent)` (by anything in it), `find_unresolved_writing(Name)` |
| `Mentions` | Mention by Name | `find_named(Name)`, `find_called(Name)` (called only) |
| `Texts` | the Digest of each Id | `find_with(Digest)`: the Ids, as declared |
| `Postings` | the inverted index: Word → (Id, count), and the length of each Id's Words | `rank(Words)`: a Ranking by BM25 of all that have a Word |
| `Meanings` | Meaning by Model and Digest | `find_missing(Model, Digests)`, `find_nearest(Model, Vector)`: Digests, nearest first; `put(Model, Digest → Vector)`, `keep_only(Model, Digests)` |
| `Notes` | Note by Path, by Author | `find_of(Path)` as noted, `find_all` and `find_by(Author)` by path then as noted, `add(Anchor, Author, text)`, `forget(Author, Paths)` |

### The file

- **`Database`** — one file of tables, kept in one `Form`. It alone answers for who may read and write when: readers
  never wait, one writer waits for another at most a minute, the last to close leaves the one file and nothing
  beside it. Asked: `open(path)` (made when absent), `form`, `remake(Form)`, `snapshot()`, `write()`,
  `backup(to)`, `close()`.
- **`Form`** — the shape of the tables, by number, and which tables outlive remaking (notes, meanings).
- **`Snapshot`** — the file at one moment, for reading. **`Transaction`** — one writing, all or nothing.

### Following and ranking

- **`Dependents`** — one way of being dependent on a declaration. All answer `users(front)`: the Ids that depend
  on any in the front (§5.3).
- **`Reach`** — the transitive dependents of some declarations, each at its fewest steps. Holds Id → step. Made by
  `Reach.of(seeds, steps?, dependents)` (§4) from Declarations and Dependents; asked: its Ids, by step then Id.
- **`Fusion`** — reciprocal rank fusion of Rankings, with what is found in one file lifting each other. Holds Id →
  score. Asked: `add(Ranking)`, `lift(file of)`, `top(limit)` (§5.4).

### The whole

- **`Code`** — the last reading as kept, over one view of the Database: Stamp (none before the first), Epoch, Files,
  Declarations, Uses, Mentions, Texts, Postings, Meanings. It alone answers the questions about code, and alone
  replaces it. Asked: the questions of §4, `missing(Model, Digests)`, `replace(reading, Epoch, fresh?)`.
- **`Store`** — the file `arch.db` (`Store::NAME`, which who keeps it asks for to find it and to leave it out of the
  code). Holds the Database. Asked: `open`, `code()`, `notes()`, `keep`, `note`, `forget`, `copy(to)`, `close`.

## 2. How the smaller make the larger

```
Store
├── Database ── Form, Snapshot, Transaction
├── Notes ── Note ── Anchor (Path, Qualified), Author
└── Code ── Stamp, Epoch
    ├── Files ── File ── Path, Language
    ├── Declarations ── Declaration ── Id (Epoch), Kind, Name, Qualified, Signature, Span, Extent
    ├── Uses ── Use ── Id, Line, Target
    ├── Mentions ── Mention ── Id, Line, Name
    ├── Texts ── Id → Digest
    ├── Postings ── Word → (Id, count)
    ├── Meanings ── Meaning ── Model, Digest, Vector
    ├── Reach ── Dependents (Uses, Calls)
    └── Fusion ── Ranking
given: Reading (Files, declarations, Words, Texts, uses, mentions), Embedder, Question, Pattern, Selector, Directory
```

## 3. The order

| Layer | Concepts | Needs |
|---|---|---|
| 0 `db` | Database, Form, Snapshot, Transaction | nothing of the store |
| 1 values | §1 primitives | nothing |
| 2 entities | File, Declaration, Target, Use, Mention, Text, Meaning, Note, Embedder | 1 |
| 3 the reading | Reading | 1, 2 |
| 4 collections | Files, Declarations, Uses, Mentions, Texts, Postings, Meanings, Notes | 0, 1, 2 — each only its own entity |
| 5 following and ranking | Dependents, Reach (Declarations, Uses, Mentions); Fusion (Ranking, Id) | 1, 2, 4 |
| 6 the code | Code | 0, 1, 2, 3, 4, 5 |
| 7 the store | Store | 0, 1, 3, 4 (Notes), 6 |

Every need, by concept: Database → Form, Snapshot, Transaction. Values → values below them in the table. File →
Path, Language. Declaration → Id, Path, Kind, Name, Qualified, Signature, Span, Extent. Target → Id, Extent. Use →
Id, Line, Name, Target. Mention → Id, Line, Name. Text → Digest. Meaning → Model, Digest, Vector. Note → Anchor,
Author. Embedder → Model, Vector. Reading → Stamp, Epoch, File, Declaration, Use, Mention, Text, Words. Each
collection → the view, its entity and its values. Dependents → Declarations, Uses, Mentions. Reach → Declarations,
Dependents. Fusion → Ranking, Id, Path. Code → its collections, Reach, Dependents, Fusion, Reading, the view. Store
→ Database, Form, Code, Notes, Reading, Embedder, Epoch. None of these comes back to itself.

Where two seemed to need each other, a value stands between them, and only the higher one knows it:

- A Declaration and its holder: the holder, Qualified and Extent are values fixed at keeping; no Declaration knows
  another.
- Uses and Declarations ("in it", "most used"): Uses take an Extent or an Id; Code counts the uses.
- Notes and Declarations: a note is on an Anchor, not on an Id.
- Meanings and Texts: both know the Digest; neither knows the other.
- Remaking and Notes: the Form names the tables that outlive it; the Database copies the columns both forms share,
  and knows no Note.
- The reading and the code: the Reading gives entities; Code keeps them, and no collection knows the Reading.
- Code and Store: Store makes Code over a view; Code knows no Store.

**Modules.** Layer 0 is the module `db`, of its own. Layers 1, 2, 4 and 5 are three namespaces: `code` (Path to
Span, Signature, Place, Stamp, Epoch, Id, Extent, Pattern, Selector, File, Declaration, Target, Use, Mention, Files,
Declarations, Uses, Mentions, Dependents, Reach), `search` (Word, Words, Digest, Model, Vector, Question, Ranking,
Text, Meaning, Embedder, Texts, Postings, Meanings, Fusion), `notes` (Author, Anchor, Note, Notes). `search` and
`notes` need `code`; `code` needs neither; they need each other not at all. Reading, Code and Store are the root,
`store`, which needs all three.

## 4. The main flows

```
Store.open(path):
    database = Database.open(path)                         -- made when absent
    if database.form ≠ FORM:
        with database.write() as t:                        -- ≤ 1 minute, else Busy
            if database.form ≠ FORM: database.remake(FORM) -- of several, one remakes; the others find it done
                                                           -- notes, meanings kept by shared columns; code gone
Store.code():   Code(database.snapshot())
Store.notes():  Notes(database.snapshot())

Store.keep(reading, embedder?):
    if reading.problems() → Malformed(first problem)
    fresh = {}                                                    -- Digest → Vector, by embedder.model
    loop:                                                         -- a minute after first waiting, Busy
        if embedder:
            missing = self.code().missing(embedder.model, reading.digests()) − fresh
            fresh += embedder.vectors(reading.texts(missing))     -- outside the lock; fails → Embedder(why), nothing changed
        with database.write() as t:                               -- ≤ 1 minute, else Busy
            if embedder and Code(t).missing(embedder.model, reading.digests()) − fresh:
                abandon t; continue                               -- another keeper dropped some meanwhile
            Code(t).replace(reading, Epoch.new(), embedder ? (embedder.model, fresh) : none)
            → Kept                                                -- committed, or nothing at all

Code.replace(reading, epoch, fresh?):
    files, declarations, mentions .replace(the reading's, by epoch)
    uses.replace(reading.uses(epoch), one per (user, line, written, target))
    texts.replace(Id → Digest); postings.replace(Id → reading.words(i))
    if fresh (model, vectors): meanings.put(model, vectors); meanings.keep_only(model, reading.digests())
    stamp = reading.stamp; epoch = epoch

Code.missing(model, digests):  meanings.find_missing(model, digests)

is of (stamp):   code.stamp = stamp                              -- no stamp before the first keeping

the one (selector):
    for r in selector.readings():
        if r has a path and not files.has(path): continue
        File(p)      → One(declarations.get_file(p))
        At(p, n)     → answer(declarations.find_at(p, n) without files and impls)
        Named(p?, x) → answer(declarations.find_named(x, p) ∪ declarations.find_ending(x, p), without files, impls)
    answer: none → Nothing("`x` is nothing that is declared here"); one → One;
            more → Several(each Place and Signature, as declared)

by what it is known (id):
    id.is_of(code.epoch) ? (declarations.get(id) → One, else Nothing) : Stale

called so (pattern, limit):
    declarations.find_called(pattern) without impls,
    ordered by: name folded equals pattern folded first, then count of uses of (d) most first, then Id; first limit

in a file (path):     declarations.find_in(path) whose kind shows in a file (§5.1), as declared
how many:             declarations.count
files under (dir):    files.find_under(dir), each with its Language and tests

uses of (d):   uses.find_into(d.extent) whose user ∉ d.extent, by user then line
uses by (d):   uses.find_from(d.extent) whose target is certain and outside d.extent, by user then line

maybe uses (d):
    if d is a file: none
    ms = mentions.find_named(d.name) whose by ∉ d.extent
    if d is callable and some of ms are called: only those
    by who, then line

unused (dir):
    for f in files.find_under(dir), by path, not of tests:
        for d in declarations.find_in(f.path), as declared, whose kind may be unused (§5.1),
                not test code, not implementing:
            other(x) = x ∉ d.extent
            used = uses.find_into(d.extent) has a user other
                or some n in declarations.find_named(d.name), n ≠ d: uses.find_of(n.id) has a user other
                or uses.find_unresolved_writing(d.name) has a user other
                or mentions.find_named(d.name) has a by other
            if not used: give d

Reach.of(seeds, steps?, dependents):                  -- each Id enters once, and there are finitely many
    inside = all Ids of the seeds' extents; seen = inside
    zero = lift(inside) − seen; record zero at 0; seen += zero
    front = inside ∪ zero; step = 0
    while front and (no steps or step < steps):
        step += 1
        next = (∪ of d.users(front) for d in dependents) − seen
        next = (next ∪ lift(next)) − seen; record next at step; seen += next; front = next
    give recorded, by step, then Id

lift(ids): until nothing is added:
    a member adds its holder; anything adds each callable in declarations.find_enclosing(it)

reach (d, steps):   Reach.of([d.extent], steps, [Uses])

tests of (paths, with calls?):
    seeds = declarations.get_file(p).extent for each kept p     -- whole files, so `import bank` reaches from a seed
    dependents = [Uses] + (with calls ? [Calls] : [])
    found = Ids of seeds ∪ Reach.of(seeds, no limit, dependents)
    tests = those d in found that are test code, or whose files.get(d.path) is of tests
    give files.get(d.path) of each test, once each, by path

about (question, limit):
    fusion = Fusion()
    fusion.add(postings.rank(question.words) without files and impls)
    if question has a vector:
        fusion.add(the Ids of texts.find_with(g) for g in meanings.find_nearest(question.model, question.vector),
                   in that order, without files and impls, first 10 × limit)
    fusion.lift(id → declarations.get(id).path)
    give fusion.top(limit)

notes of (path):     notes.find_of(path)
all notes:           notes.find_all
notes by (author):   notes.find_by(author)
note (anchor, author, text):  with database.write() as t: Notes(t).add(anchor, author, text)
forget (author, paths):       with database.write() as t: Notes(t).forget(author, paths)
copy (to):           database.backup(to)      -- from one snapshot, written beside `to`, then renamed onto it
close:               database.close()
```

## 5. Where the cases differ

**5.1 `Kind`.** All share a name and these traits; each kind is one row, and a kind not in the table is
*ordinary*. One more is one row.

| Kind | called so | the one | in a file | may be unused | in reach |
|---|---|---|---|---|---|
| file | by its name, the last segment of its path | by path only | no | no | — |
| impl | no | no | yes | no | — |
| module | yes | yes | yes | no | — |
| function, method (*callable*) | yes | yes | yes | yes | holds what is reached in it; calls are its dependents |
| field, enum member (*member*) | yes | yes | no | no | lifts to its holder |
| class, enum, ordinary | yes | yes | yes | yes | — |

**5.2 `Target`** of a use. All are what a use is of; they differ in whether they are certain and shown.

| Target | certain | in uses by | counts for unused |
|---|---|---|---|
| Declaration (an Id; a file when `import bank`) | yes | when outside | when it is in it, or is a namesake |
| Package (`requests`) | yes | yes | no |
| Library (`std`) | yes | yes | no |
| Unresolved (of several, unknown, or only of a file) | no | no | by the name it writes |

Which of the unresolved it is was never asked, so it is not kept. One more target is one row and one variant.

**5.3 `Dependents`** — who depends on a declaration, as `Reach` follows it. *Uses*: the users of
`uses.find_into(x.extent)` for each x in the front. *Calls*: the `by` of `mentions.find_called(x.name)` for each
callable x in the front. One more is one more kind that answers `users`; `Reach` does not change.

**5.4 Rankings** of `about`. All give a Ranking; `Fusion` treats them alike. *Words*: BM25 (k1 = 1.2, b = 0.75)
over each declaration's Words, all that have a word of the question; a question of no words ranks nothing.
*Meaning*: cosine to the question's Vector, of the question's Model only, the nearest 10 × limit. One more is one
more `add`. Fusion: score(d) = Σ over rankings 1 / (60 + rank of d there); lifted, final(d) = score(d) + 0.1 × Σ
score of the others found in d's file; `top` orders by final, then Id.

**5.5 Answers.** The one: `One | Several(places) | Nothing(why)`. By Id: `One | Stale(read again since; ask once
more) | Nothing`. Keeping: `Kept | Busy(a minute passed) | Malformed(the problem) | Embedder(why, from outside) |
Io(why, from outside)`. Noting and forgetting: `Done | Busy | Io`. Selector readings, tried in order, the first
whose path is kept deciding: the whole text as a path; `path:line` (split at the last `:`, digits after it);
`path:name` (split at the last `:`); the whole text as a name.

## Decided

- The holder given must be the one the lines say: within a file, declarations come by first line, then longer
  first, then as given; spans never cross; each path is one file; each file has one declaration of kind file, first
  of it, holding all of it; each reference is in the reading. Else keeping is Malformed and changes nothing. So all
  a declaration holds follows it at once, and an Extent is a range.
- A file's Name is the last segment of its path, whatever the reader called it.
- An Id carries a random Epoch, so no Id of a store made anew is taken for one of the new.
- "In it" means at any depth. "Itself", for uses, unused and reach, is it and what is in it.
- With `*`, the pattern fits the declaration's name whole; without, a part. Exact match in **called so** is equal
  when folded; in **the one** and for namesakes, equal as written. "Most used" is the number of **uses of** it.
- For **unused**, a namesake counts by the certain uses of it alone, not of what is in it: the requirement counts a
  use of what is called the same.
- An unresolved use writes the last identifier of its written name; package and library uses count for no
  namesake.
- Reach holds both what was reached in a function and the function. Tests of a file include the tests in it; a
  test's file is given, whether or not the whole file is of tests.
- Words come per declaration, split by the reader; the store folds and stems them, and splits a question by
  `Word::split`, which it offers to the reader. No word is dropped. Words live in Postings, per Id; a Text is only
  for meaning, and its text is not kept: nobody asks for it.
- By words, all that have a word are ranked, so no depth cuts what a file's lift could raise; by meaning, every
  declaration is near to some degree, so only the nearest 10 × limit are found.
- An unread store is code with no stamp and nothing in it: it is of no stamp, and finds nothing.
- The embedder is asked before the writer's lock, so its time never counts against another writer's minute. A
  keeper that finds, once it writes, that another dropped meanings it needs asks the embedder again for those only;
  a minute after it first waited without keeping, it is Busy.
- Questions about one take a Declaration this Code gave, by **the one** or by Id.
