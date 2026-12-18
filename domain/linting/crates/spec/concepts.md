# Concepts: arch.spec, read

Made from `requirements.md` alone, then brought to the code: this says the code as it is. Where the code departs
from what was designed, it says what the code does, and why, under **Departed**. KDL is read and written by a KDL
library that keeps every byte (spaces, comments, `\`), the lock's TOML by a TOML library, patterns by `globset`:
none of them is written here.

## 1. The concepts

Each is a type of its own, in a file of its own named for it: `Line` in `line.rs`. The crate is flat: `src/` has
one file per concept and `lib.rs`, which only says what is in it.

**Primitive values**

- `Line`: where in the text of a spec a line is, counted from 1; it shows itself as `arch.spec:2`. Asked: `at(text,
  offset)`, `number()`.
- `Name`: what a rule or a layer is called by. Asked: its text.
- `Path`: a place in the repository from the root, its names apart by `/`; the empty path is the root. Asked:
  `directories()` (those it is in, shortest first), `below(directory)`, `join(path)`, `stem()` (the last name less
  its last ending; `.gitignore` has none, `a.tar.gz` gives `a.tar`), `is_root()`.
- `Location`: where a module's file is, as written: a URL or a path from the root. Asked: its text.
- `Level`: how general a layer is: `std`, `external`, `domain`, `entrypoint`, the most general first. It is the
  `config` crate's, which rules are compiled with; this crate gives it on.
- `Section`: a kind of line at the top, in the order of the form: languages, rules, paths, checks, layers.
- `Value`, `config`'s: what a check's line gives its rule: a text, a whole number in 64 bits, a fraction, `#true`,
  `#false`. The spec reads one from each KDL value it keeps (`value::read`).
  Asked: `read(entry)` (refused: `#null`, `#inf`, `#nan`, a number past 64 bits, a type annotation), and as JSON.
- `Command`: what a rule may run: a program and the words its arguments start with, as one text. Asked:
  `read(text)` (none when blank), `lets(program, arguments)`. The host runs a rule's commands by it.
- `Digest`: a SHA-256, written as 64 lowercase hex digits. Asked: read from its text, shown as it.
- `Point`: one point of what the spec's words mean. Asked: `speaks_of(word)`: one of its backtick spans is the word,
  or starts with it and a space.
- `Quoted`: a text as KDL writes it, between quotes, with `"`, `\`, control characters, line breaks and what turns
  the direction of text escaped. Every place that writes a KDL string writes it so: a module's line, `arch.accepted`,
  and arch's `Draft::replace`.

**Entities**

- `Word`: a word of the spec's own: `language`, `architect`, `rule`, `ignore`, `tests`, `layer`, `describe`, `model`.
  Asked: `of(text)` (none: the text is a check's rule), `as_str()`, `said_inside()` (in a layer), `section()`.
- `Reason`: what is wrong with a line, in the words and names it is about, as texts: one case for each in §5.
- `Refusal`: why a spec does not read: one `Reason`, at a `Line`. Asked: its text, `arch.spec:2: …`. It is an error.
- `Chain`: the names of layers one inside the other, outermost first; the empty chain is the top. Asked:
  `plus(name)`, `names()`, its text (`apps/api`).
- `Pattern`: a path of the spec as written; `*` is one name, `**` any number of them. Asked: `read(text)` (none when
  no pattern), `matches(path)` (all of it), its text.
- `Instance`: where a layer would hold a file: the path tried against its patterns, the instance's path, the file's
  path below it (none when the file is its instance).
- `Node`: a line of a spec with what it holds, a view of the KDL library's node and the text it is in. Answers for
  what a line says. Asked: `word()`, `line()`, `written()`, `end()` (where something can come after it), `inside()`,
  `refuse(reason)`, `texts()` (its arguments, all texts), `paths()` (the same, one at least), `reason()` (its
  property `reason`, not blank), `properties_only(keys)`, `only(keys)` (no other property, no line inside), and
  `config(keep)`: the line as a rule reads it.
- `Document`: a text read as KDL, every byte kept. Answers for what was written where. Asked: `read(text)` (refused
  at its first mistake, at its line), `nodes()` (the top ones; what is commented out is none), `footer()` (what is
  after the last line), `last(word)`, `with_line(line, after)` (§4).
- `Description`: what a layer says of itself, its `describe` line: what it is for, the `Level` it says if any.
  Asked: `read(node)`, `what()`, `level()`.
- `Module`: a file of code the spec names by where it is, of one of two kinds (§5): a language, a rule. Answers for
  its own line. Asked: `word()`, `texts()`, `location()`, `anchors()` (the words after whose last line it goes, in
  turn), and its line as text: `rule "uses" "<url>"`, through `Quoted`.
- `File`: a file to place, of one of two kinds (§5): `Plain`, or `Stem` (one with the directory of its stem). Answers
  for where it may be held. Asked: `path()`, `instances()` (shortest first), `within(instance)` (the same kind of file
  at the path below the instance).
- `Place`: a layer a file is in: its name, the instance's `Path` from the root, the level it is.
- `Overlap`: a file's `Path`, and two layers beside each other, as `Chain`s, that both claim it.
- `Unmatched`: a layer, as a `Chain`, and one of its `Pattern`s that claims no file.
- `Layer`: a part of the repository, named. Holds its `Name`, its `Description` if any, the level it is (said, else
  that of the nearest layer around that says one, else none), its `Patterns`, the layers inside it (a list of
  `Layer`), its `Line`. Answers for which instance of a file it claims. Asked: these, `read(node, level around)`
  (its own line and its `describe`, nothing inside), `holding(layers)`, `claim(file)` (the first of the file's
  instances that one of its patterns matches).
- `Language`, `Architect`: a `Location` and a `Line`. Asked: `read(node)`, these; `Language.module()`.
- `Rule`: what judges checks: the `Name` checks call it by, a `Location`, its `Command`s, a `Line`. Asked:
  `read(node)`, these, `module()`.
- `Ignore`, `Tests`, `Except`: a line of paths (§5). Hold `Patterns`, a `Line`, and a reason but for `Tests`. Asked:
  `read(node)`, these.
- `Check`: a line a rule judges. Holds the rule's `Name`; the line as the rule reads it, a `config::Config`, less its
  own `except` lines (the lines inside those stay: they are the rule's); the `Chain` around it; its text as written;
  its `Except`s; its `Line`. Asked: `read(node, around)`, these.
- `Draft`: a spec as read, whose checks may still call rules it does not declare. Asked: `languages()`,
  `architects()`, `rules()`, `layers()`, `checks()`, `ignores()`, `tests()`, `modules()` (the languages', then the
  rules'), `undeclared()`; read from its text (`FromStr`).
- `Spec`: a draft whose every check names a rule it declares. Asked: made of a draft (`TryFrom`), read from its text
  (`FromStr`), and as the draft (it is one, by `Deref`); its file, `arch/arch.spec`.
- `Lock`: what the spec pins: the spec's `Digest`, and a `DigestMap`. Asked: `new(digest, digests)`, `spec()`,
  `digests()`, read from its text (`FromStr`, else ``arch.lock does not read: run `linter lock` ``), its text
  (`Display`).
- `Glossary`: what the spec's words mean, as points, kept in the package as the head of `glossary.rs`. Asked:
  `text()`, `about(word)`.

**Collections, maps and indexes**

- `Patterns`: the paths of one line. Asked: `read(texts)` (refused with the first that is no pattern), `iter()`,
  `holds(path)` (one matches it), `names(path)` (one is that path as written), `unmatched(paths)` (those that match
  none of them).
- `Files`: all the files there are. Asked: `iter()`, `matched_by(pattern)` (it matches where a layer could hold one).
- `Layers`: layers beside each other, in the order written; a view over any list of `Layer`. Asked: `find(name)`,
  `get(chain)`, `place(file)`, `overlaps(files)`, `unmatched(files)`, `inside(chain)`.
- `Rules`: the rules, in the order written, a list that is its rules. Asked: `add(rule)` (refused: the same name
  twice), `get(name)`, `contains(name)`.
- `Checks`: the checks, in the order written, a list that is its checks. Asked: `add(check)`, `undeclared(rules)`.
- `DigestMap`: the `Digest` of what each URL answered, by URL, in the order of the URLs. Asked: `get(url)`,
  `keep(url, digest)` (unless it has one), `iter()`.

**Interfaces**

- `Stored`: a file kept beside the spec in `arch/`: its path, read from its text (`FromStr`) and written as it
  (`Display`). `Lock` is one, and so is arch's `Accepted`; arch's `Kept` reads and saves any of them alike.

**Processes, the verbs**

- `text.parse::<Draft>() -> Draft | Refusal`, then `Spec::try_from(draft) -> Spec | Refusal`; `text.parse::<Spec>()`
  does both.
- `format(text) -> text | Refusal`: the one form. Needs only KDL.
- `add(text, module) -> Already | Now(text) | Refusal`: names a module.

## 2. How the smaller make the larger

```
Spec ─ Draft
       ├─ Language*, Architect* ─ Location
       ├─ Rules ─ Rule ─ Name, Location, Command*, Line
       ├─ Ignore*, Tests* ─ Patterns ─ Pattern
       ├─ Checks ─ Check ─ Name, Config (of Values), Chain ─ Name*; Except* ─ Patterns
       ├─ Layers ─ Layer ─ Name, Description ─ Level; Level, Patterns, Layer*
       └─ modules() ─ Module* ─ Word
Layers.place(File ─ Path, Instance*) ─ Place*     Layers.overlaps(Files) ─ Overlap*     Layers.unmatched(Files) ─ Unmatched*
Document ─ Node ─ Line        Refusal ─ Line, Reason        Lock ─ Digest, DigestMap        Glossary ─ Point
```

## 3. The order

Each layer uses only those below it; within a layer, none uses another. What each needs:

| | concept (needs) |
|-|-|
| 0 | Line, Name, Path, Location, Level, Section, Command, Digest, Point, Quoted, Reason, Stored: none |
| 1 | Word (Section); Refusal (Line, Reason); Chain (Name); Pattern (Path); Instance (Path); Value (Reason); DigestMap (Digest); Glossary (Point); Module (Word, Quoted) |
| 2 | Node (Line, Reason, Refusal, Value); Patterns (Pattern, Path); File (Path, Instance); Place (Name, Path, Level); Overlap (Path, Chain); Unmatched (Chain, Pattern); Lock (Digest, DigestMap, Stored) |
| 3 | Document (Node, Line, Reason, Refusal, Word); Description (Level, Node, Reason, Refusal); Files (File, Pattern); Language, Architect (Location, Module, Node, Reason, Refusal, Line); Rule (Name, Word, Location, Command, Module, Node, Reason, Refusal, Line); Ignore, Tests, Except (Patterns, Node, Reason, Refusal, Line) |
| 4 | Layer (Name, Description, Level, Patterns, File, Instance, Node, Reason, Refusal, Line); Check (Name, Node, Chain, Except, Refusal, Line); Rules (Rule, Name, Reason, Refusal); format (Document, Word, Section, Refusal); add (Document, Module, Node, Reason, Refusal) |
| 5 | Layers (Layer, File, Files, Path, Chain, Name, Place, Overlap, Unmatched); Checks (Check, Rules) |
| 6 | Draft (Language, Architect, Rules, Checks, Check, Ignore, Tests, Layer, Layers, Location, Module, Document, Node, Word, Chain, Reason, Refusal) |
| 7 | Spec (Draft, Reason, Refusal) |

Where a circle threatened, it was cut so:

- A `Layer` reads its own line and its `describe` only; the draft reads the lines inside and gives them to it
  (`holding`), so a layer never needs the checks it holds.
- A `Layer` holds the layers inside as a slice of `Layer`, and knows no `Layers`: who asks wraps that slice in one.
  The tree is one concept nested in itself, not two that need each other.
- A `Spec` is made of a draft; the draft does not know the spec.
- A `Word` knows its `Section`; the section knows no word. `format` asks the word.
- A `Reason` names words and names as texts, never the `Word`.
- A `File` gives `Instance`s that hold only paths, and makes the file below one itself (`within`).
- A `Check`, a `Place`, an `Overlap` and an `Unmatched` know layers by `Chain` or `Name`, never the `Layer`; who
  needs the layer asks `Layers.get(chain)`.
- `add` and `format` need only `Document`, never the draft.
- A file of the crate that declared modules and held a type they use would be in a circle with them: so no file but
  `lib.rs` declares a module, and every type has a file of its own beside the others.

## 4. The main flows

```
Draft::from_str(text):
    document = Document.read(text)                       -- else Refusal(no KDL, the line of its first mistake)
    draft = Draft::default()
    draft.layers = draft.read_lines(document.nodes(), Chain::top, no level)
read_lines(nodes, around, level) -> list of Layer:
    for node in nodes: layer = read_line(node, around, level)
        a layer -> one beside it of its name -> refuse(node.line(), layer twice); else keep it
read_line(node, around, level):
    match Word.of(node.word()):
        model                                    -> refuse(model, not said since 0.1.4)
        in a layer, not word.said_inside()       -> refuse(word belongs outside every layer)
        layer     -> layer = Layer.read(node, level)
                     inner = read_lines(node.inside() less `describe`, around.plus(layer.name()), layer.level())
                     give layer.holding(inner)
        language  -> add_new(languages, Language.read(node))       -- refused: the same location twice
        architect -> add_new(architects, Architect.read(node))     -- refused: the same location twice
        rule      -> rules.add(Rule.read(node))                    -- refused: the same name twice
        ignore    -> ignores += Ignore.read(node)
        tests     -> tests += Tests.read(node)
        describe (at the top), none -> checks.add(Check.read(node, around))

Language.read(node), Architect.read(node):
    exactly one argument, a text; no property, no line inside   -- else refuse: usage, not a text, property, inside
Rule.read(node):
    two arguments, texts (else usage); the first no Word (else a rule named by a word); no property
    each line inside: word `run` else refuse(not run); one text or more, none blank (else no command); nothing else
Ignore.read(node), Except.read(node):  paths(): one text or more; Patterns.read else refuse(no pattern);
                                       reason(): a text, not blank; only(["reason"])
Tests.read(node):                      texts(), none or more; Patterns.read else refuse; only([])
Layer.read(node, level around):
    texts(): a name, then one path or more (else usage); no property; Patterns.read else refuse
    the lines inside of word `describe`: a second -> refuse(described twice, at its line); Description.read(first)
    level = description.level() ?? level around
Description.read(node):
    texts(); only([]); last: not blank, no level, else refuse(no text); before it at most one (else usage), a Level
    (else refuse with the four)
Check.read(node, around):
    config = node.config(keep: lines inside that are not `except`)
        each argument and property value, here and in every line kept, at any depth: Value.read else refuse
        a property twice in one line -> refuse(at that line)
    excepts = Except.read each line inside of word `except`
    Check(Name(node.word()), config, around, node.written(), excepts, node.line())
Spec::try_from(draft):
    first = draft.undeclared().first()
    first ? refuse(first.line(), no rule declared, first.rule()) : Spec(draft)

Layers.place(file), from base = root -> list of Place, outermost first:
    the first layer, as written, with instance = layer.claim(file), else []
    place = Place(layer.name(), base.join(instance.path), layer.level())
    [place] + Layers(layer.inner()).place(file.within(instance), from place.instance), when there is a file below
Layer.claim(file):  first instance of file.instances() whose `tried` its patterns hold
File.instances():
    each directory d of path:  Instance(tried d, path d, below path.below(d))
    a Stem file:               Instance(tried stem, path stem, below none)
    the file itself:           Instance(tried path, path Stem ? stem : path, below none)    -- an empty path has none

Layers.overlaps(files), around = top:
    for each file: claims = layers, as written, with layer.claim(file)
        two or more -> Overlap(file's path, around.plus(first), around.plus(second)); this file is done
        one, with a file below -> Layers(its inner()).overlaps of that file, around.plus(its name)
Layers.unmatched(files), around = top:
    for layer in layers, as written:
        each pattern of layer that files.matched_by() not -> Unmatched(around.plus(layer.name()), pattern)
        claims = files with layer.claim(file)              -- the layer as if alone: what a sibling holds counts
        claims not empty -> Layers(layer.inner()).unmatched(Files(file.within(instance) for each, when there is one),
                            around.plus(layer.name()))
Layers.inside(chain): walk down the chain by find(name), else []; then each layer, as written, as a Chain from there,
                      followed by those inside it
Layers.get(chain):    walk down all but the last name by find(name); find(last)

add(text, module):
    document = Document.read(text)                      -- else Refusal(no KDL)
    a top node of word module.word() and texts exactly module.texts() -> Already
    anchor = document.last(word) for the first word of module.anchors() that has one, else none
    (new, line) = document.with_line(module's line, after = anchor)
    Document.read(new) has such a node ? Now(new) : refuse(line, no place for module's line)
Document.with_line(line, after):
    none:     line and a line break, before the first byte; it is on line 1
    a node:   at node.end(): its end, after what it holds and its `\` lines; past a comment at the end of its line,
              when only that is left there. A line break, then the line. Every other byte as it was.

format(text):
    document = Document.read(text)                      -- else Refusal(no KDL)
    the text above the first node, up to its last blank line, is the header: its comments, then a blank line
    the top nodes, sorted stably by section (Word.of(word)?.section() ?? checks); a blank line between sections
    Form.line(each, depth 0), with what is above it: for the first node, what is above it less the header
    Form.comments(document.footer()); one line break at the end
Form.line(node, above, depth):
    Form.comments(above, depth): each comment on its own line, depth × 4 spaces in; a blank line among or after them
        is one blank line, none at the start of all or of a block
    head: the word and the entries as written (name=value), one space apart; before the first that would not fit in
        120 columns with " \" after it, " \" and a new line four spaces further in
    the lines inside written on one line, with no comment at any depth, and all of it within 120 columns:
        head " { " the lines inside, as written, apart by "; " " }"
    no line inside, but braces: head " {}"
    else head " {", each inside by Form.line(depth + 1), the comments after them, no blank line before "}" depth × 4
        spaces in
    a comment at the end of the line, after its terminator, stays there; then a line break

Lock.text():  "# Written by `linter lock`." and its TOML: spec = digest; [modules] url = digest, by url sorted
Lock.read(text):  TOML of exactly `spec`, a Digest, and an optional [modules] of URL = Digest; else unreadable
Glossary.about(word):  points = those that speaks_of(word); none -> nothing
                       else "`word` is a word of arch.spec itself; …" , a blank line, and the points, as written
```

## 5. The kinds

- **`Module`**: all have a word, texts, a line made of them, and anchors. `Language`: texts (location), anchors
  [`language`]. `Rule`: texts (name, location), anchors [`rule`, `language`]. One more is a case with its word,
  texts and anchors; `add` does not change.
- **`File`**: all give their directories, then themselves. `Plain` is its own instance; `Stem` is also the directory
  of its stem, before itself, and its instance as itself is the stem. One more is a case with its `instances()`.
- **Lines of paths**: all hold `Patterns` and a `Line`, asked the same. `Ignore` (top, a reason): not looked at.
  `Tests` (top, no reason, no path needed): more test code. `Except` (in a check, a reason): where the check does
  not hold. One more holds `Patterns`, its reader, and is said in `read_line`.
- **`Word`**: each says whether it is said in a layer and its `Section`: `language` → languages; `rule`, `architect`
  → rules; `tests`, `ignore` → paths; `layer` (also in layers) → layers; `describe` (in layers), `model` (nowhere) →
  checks. One more word is a case with these two, and a line in `read_line` that calls its reader; the form does not
  change.
- **`Stored`**: `Lock` (`arch/arch.lock`) and arch's `Accepted` (`arch/arch.accepted`). One more is a type with its
  path, `FromStr` and `Display`.
- **`Reason`**: no KDL; `model`, not said since 0.1.4; a word that belongs outside every layer; a line not as its
  word takes it (its usage); not a text; a property not read; a line inside one that takes none; no path; no reason
  (blank or missing); no pattern; no command (blank or missing); a line inside a rule that is not `run`; a rule named
  by a word; no text of what a layer is for; no level, with the four; twice (a language or an architect, a rule, a
  layer beside another, `describe`, a property); `#null`; a number past 64 bits, `#inf`, `#nan`; a type annotation;
  no place for a module's line; no rule declared: ``no `rule "<name>" "<url>"` is declared: linter add <name>``.

## Decided

- `model` anywhere is refused when read; in the form it is among the checks.
- `describe` at the top is read as a check, which names a rule nobody declares: refused by a `Spec`, not by a
  `Draft`, as before this design. The requirements say `describe` is said in a layer, and that any other word is a
  check; what is at the top they leave open, and the code answered so already.
- Rules and architects are one section of the form, as written among themselves.
- The lines inside a layer keep their order in the form; only the top goes by section.
- A name is any text, blank too; a location is any text, kept as written: the requirements refuse neither, and the
  code never did. Which location is a URL to pin is said by who downloads it (`source`), in one place.
- A pattern is refused when `globset` refuses it (a `**` that is not a whole name, an unclosed `[`); `*` never
  crosses `/`.
- A path is among the paths of a line when a pattern matches the path itself; a pattern matches none of the paths
  given when it matches none of them so.
- A layer that says no level, with none around that says one, has none.
- `except` lines are taken from the check alone, not from the lines inside it. Their paths are matched against paths
  from the root, as the host has always matched them.
- A fraction is read as a 64-bit float; `#inf`, `#nan`, a number past 64 bits and a type annotation are refused, as
  values a rule cannot read.
- `run "a b c"` is one command: program `a`, arguments starting `b c`; `run "a" "b"` is two.
- A refusal of something twice names the line of the second; one about a value, the line of the node it is in; one
  of an `except`, the line of the `except`.
- Only the first overlap of a file is told.
- Inside a layer, the files that count for its inner paths are those it claims as if alone, each below its instance.
  A layer that claims files only as themselves tells its inner paths; one that claims none does not.
- `add` reads only KDL, like `format`. A module is named already by a top line of its word with exactly its texts as
  arguments. Where more follows the anchor on its line (`rule "a" "a.wasm"; a`), the new line goes right after the
  anchor, and what followed stays after it on the new line. Where the new text has no such line at that place, it is
  refused, at the line it was written on: `arch.spec:3: no place for …: write it where modules are named`.
- In the form, a comment inside a line, between its values, is not kept: the values are written as written, one
  space apart. A `/-` line is a comment above the line after it; the ` \` already written are not kept but laid out
  again; columns are counted in bytes, and a value wider than 120 alone stays on its line.
- The lock read is exactly `spec` and an optional `[modules]` of URL to digest; the first line is written, not
  demanded. The digests, the spec's too, are given. Its modules are written in the order of their URLs' texts.

## Departed

What the design said, and the code does not, and why:

- **Modules of concepts** (`text`, `kdl`, `path`, `layer`, `spec`, `form`, `add`, `lock`, `words`): the crate is
  flat. A module file that holds a type its children use is in a circle with them (`cycles "files"`), and a type
  named as its module (`path/path.rs`) is refused by the compiler's lints; a module of declarations alone would be a
  file that says nothing. The order of §3 holds between the files.
- **`Url`, and `Location` of two kinds**: one text. Nothing here, and none of the crate's users, asks which kind a
  location is; `source` decides which are downloaded, by its own test.
- **`Name.read` refusing a blank name, `Pattern.read` refusing what `globset` takes, `Patterns.holds` also matching
  a directory the path is in, `Tests` needing a path, `describe` refused at the top**: each was the design deciding
  what the requirements left open, where the code answered otherwise; the code's answer stays (see Decided).
- **`Check` holds its `Node`**: it holds the `config::Config` made of it, which is what its rule is given and what
  the host sends; a `Node` is a view of a text, and a check outlives the text.
- **`Node.comments_above`, `end_comment`, `close_comment`, `inline`, `Document.header`, `blank_before`**: the form
  asks them of the KDL library's node in `form.rs`, as `Form` writes. A node of twelve questions is the most one type
  is let have here, and these are asked by the form alone.
- **`Lock.of`**: `Lock::new`. **`Glossary` is the head of `glossary.rs`**, as `about.rs` was.
- **`add` between two line breaks where more follows the anchor on its line**: the code puts the line after the
  anchor, before what followed, which reads the same; it did so before.
- **`Stored`, `DigestMap`, `Quoted`, `Reason`** were not designed: the reviewers asked for one interface of the files
  of `arch/`, a map of digests is named by what it holds, a text written into KDL has one writer, and a refusal's
  reason is a closed set of cases.
