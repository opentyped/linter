# What the store must do

It keeps the code of one repository as it was last read, and the notes on it, in one file, and answers what is
declared where, what uses what, what is about a question, and what was noted. Who asks: the index, and through it
the architects, which read and forget notes and list the files of a directory.

## What it is given

- Where its file is. Its name is `arch.db`, and who keeps it asks for that name: to find it, and to leave it out of
  the code. Exclude the database, SQLite sidecars, workflow apply lock and numbered proposal drafts from
  automatic package evidence. Reject explicit links to these files. Git-visible source beside the database
  remains eligible even when its name starts with `arch.db`.
- The code as read, given whole each time, with a stamp: a text that says which state of the code that is.
  - Files: each by its path from the root, the language it is written in when that is known, and whether it is a
    file of tests.
  - What is declared: of each, its file, what holds it (`save` in `Wallet`), its kind (file, module, class, impl,
    function, method, field, enum member, …), its name, a line that says it (`pub fn save(&self, amount: u32)`), its
    first and last line, whether it is test code, and whether what holds it implements something (`fmt` in
    `impl Display for Wallet`). A file is declared too, and holds what is in it.
  - Uses: who uses, on which line, the name as written (`bank.save`), and what that is when certain; else the file it
    is of, the package from outside (`requests`), the language's own library (`std`), or that it is one of several
    or unknown. A use may name a file and nothing in it: `import bank`, `./wallet`.
  - Mentions: where a name is written and it is not known of what (`w.pay()` of a value nobody types), by whom, on
    which line, and whether it is called there.
  - Texts, made of what is declared and of the files under the root, which graph reads: one for each declaration
    that is no test, no field, member of an enum or variable, and in no function; its name with the one around it,
    and its file's path with its lines and the attributes and comments right above, less the lines of those inside
    it that have their own and of test code.
- Optionally, a model of meaning: a name, and for texts a vector each.
- Questions, as below; a question in words, of which the model, when there is one, makes the vector.
- Notes: of a file, the whole name in it (`Wallet.save`; none for the file itself), who wrote it, and the text.

## Keeping

- An empty database can start a project. Before using a nonempty database, recognize at least one
  project table by its primary key and stable columns. A code index, documents, workflow history or
  architecture state can each stand alone. If none matches, report a failed precondition before
  changing the journal mode, installing tables or recommending seeding. Keep database details private.
- Opening a file that is not there makes it. One that was kept in another form than this one's is made anew: what
  was read is gone, and the stamp with it, so the code is read again; notes and meanings stay, with what of them
  both forms have (a note keeps its path, name, author and text, whatever else it had). Of several that open it at
  once, one makes it anew. Only current index tables are rebuilt. Remove a retired index table only when
  its definition matches a historical one. Preserve all other tables and their rows, including documents,
  workflows, architecture decisions and unrelated data that happens to use an old index name.
- Several may read while one keeps. Who reads waits for nobody; who keeps waits for another who keeps, up to a
  minute, then fails.
- Replace the code, references and fingerprint in one transaction. A reader sees one complete snapshot.
  Reject missing reference targets, invalid declaration parents and search entries without owners.
  A failed write preserves the previous snapshot.
- The caller supplies the complete graph, including updated references from unchanged files. Declaration IDs
  belong to one snapshot. Notes retain their original path and symbol when code moves.
- When replacing declarations, use indexed foreign-key lookups. Scanning all mentions or references for
  each declaration makes refresh time grow with the product of the row counts.
- Each declaration has at most one search document. Declarations with identical text share a vector.
- On every snapshot, delete vectors with no remaining declaration, including when the model is offline.
  When a model is available, discard vectors from other models and encode only missing texts.
  A response with the wrong vector count rolls back the entire snapshot.
- Notes stay when the code is read again, and when the store is made anew.
- It can copy itself whole to another file while others use it: notes come along when the index moves.
  Publish only a complete copy and leave an existing destination untouched, even if it is empty.
  Reject an unreadable cache before initialization changes the project’s ignore rules.
- Who closes it last leaves its one file, and nothing beside it.

## What it gives back

A declaration is given with its file's path, its kind, name, the line that says it, its first and last line (from
1), whether it is test code, and what it is known by until the code is read again. Its place is `bank.py:12`. One
holds another when both are in one file, its lines are around the other's, and the other is declared after it: of
two on the same lines, the later is in the other. Its whole name is the names of it and what holds it, the file
left out: `Wallet.save`; a file's is empty.

- **Is it of this stamp**: only of the last code kept.
- **Called so** (a name, at most so many): what is called so, case aside (`AV` finds `save`, `über` finds `Über`):
  a part of the name will do; with `*`, which is any text, the whole name must fit (`sa*`); `?` and `[` are
  themselves. Files are found by their name, impls are not. What is called just so first, then the most used, then
  as declared.
- **The one** (a name): a path is that file. Else `path:name`, or a name: what is called so, or by its last part in
  what holds it (`Wallet.save`, whose whole name must end in it: `let.save` is not `Wallet.save`); a name with a dot
  of its own is itself. `path:12` is what begins on that line. A path given is the file it must be in. A file is
  found only by its path, and an impl never. Of none it says `` `x` is nothing that is declared here``; of
  several, that they are several and to ask for one by its line, each with its place and the line that says it.
- **In a file**: what it declares, as declared, without the file, fields and enum members; or, for notes, all of it.
- **How many** are declared, files counted.
- **Files under** a directory (none is all): those in it and below it, by path, each with its language and whether
  it is of tests. `[a]` in a directory is itself.
- **Uses of** one: each certain use of it, or of what is in it, by what is outside it, with who and the line, the
  name as written, and what that is. A use from inside (`save` calling `self.check()`) is no use of `Wallet`. One
  who writes the same name twice on one line uses it once there. By who, then by line.
- **Uses by** one: what it, or what is in it, uses outside it: what that is when certain, else the package or the
  language's library. Others may be left out.
- **Maybe uses** of one: mentions of its name, not by itself. Of a function or a method those where it is called,
  when there are any, else all; of a file none. By who.
- **Unused** under a directory: what is declared there that nothing but itself uses, and whose name nothing but
  itself writes. A certain use of anything called the same counts, as which of two namesakes is meant may be for a
  system or a setting to say; so does a mention of the name. Never files, modules, impls, fields, enum members, test
  code or anything in a file of tests, nor what is there as what holds it implements something (`fmt` in
  `impl Display for Wallet`). As declared.
- **Reach** of one (at most so many steps): what is known to use it or what is in it, and what uses those; each
  once, at its fewest steps, the nearest first, then as declared; neither it nor what is in it. What reaches a field
  or an enum member reaches what holds it, at the same step, and what reaches something in a function or a method
  reaches that function: so a field's holder is at step 0 (`Wallet` of `Wallet.balance`).
- **Tests of** files: the files of tests that reach any of them, at any step, each once, by path. Reaching begins at
  all that is declared in them, and at who uses one of them as a whole (`import bank`). A test is test code, or
  anything in a file of tests; a file of tests given is among them. Asked to, it also goes from a function or a
  method to where its name is called and it is not known of what.
- **About** a question (at most so many): declarations by their words and, with a vector, by meaning. A declaration's
  words are those of its name, three times, then those of its text; `save_wallet` is `save_wallet`, `save` and `wallet`;
  a question is cut into words alike. A declaration that has any word of the question is found, whatever form the word
  has (`keeping` finds `keeps`); nothing in a question tells the search what to do: `OR` and `NOT` are words. One where
  those words count more ranks higher; by meaning, the nearest rank higher. What both rank high comes first, and one
  rises with others in its file that are found; ties as declared. Files and impls are not given: what is in them is. A
  question of no words finds nothing by words; nothing kept finds nothing.
- **Notes**: of a file, in the order noted; every note on a file under a directory (none is all), by path, then as
  noted; or those of one who wrote them. Where one is: `bank.py:Wallet.save`, or the path alone. Forgetting those
  of one writer on some files forgets all theirs there, and nobody else's.

## What is not required

Nobody asks whether a declaration is public, what a file is known by, any count but that of declarations, which use
is of several or unknown, or the mentions but as above; for a declaration by what it is known; nor to change or
forget one note. Those are not to be offered.
