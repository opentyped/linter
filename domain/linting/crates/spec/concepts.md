# Concepts: arch.spec, read

Made from `requirements.md` alone, then brought to the code: this says the code as it is. Where the code departs
from what was designed, it says what the code does, and why, under **Departed**. KDL is read and written by a KDL
library that keeps every byte (spaces, comments, `\`), the lock's TOML by a TOML library, a glob is `path::Glob`, and
a line of the spec is read through `setting`, as its rules read theirs; a keyword is read from its word by
`strum`: none of them is written here. A SHA-256 is `hash::Sha256`, which serializes as its hex digits.

## 1. The concepts

Each is a type of its own, in a file of its own named for it: `Line` in `line.rs`. `src/` has one file per concept
and `lib.rs`, which only says what is in it. Two concepts are namespaces too, for what is of them: `layer::` (in
`layer/`: `Level` and `UnknownLevel`, `Chain`, `Description`, `Claim`, `File`, `Files`, `Instance`, `Overlap`,
`Places`, `Vacancy`) and `rule::` (`rule/permission.rs`, `rule/check.rs`); `Layer` and `Rule` are named at the top of
the crate as well. A document's `Node` (`node.rs`) is used beyond the document, and is beside it. A lock's `DigestMap`
is the one part that shares a file: it is the lock's `modules` table, in `lock.rs` with `Lock`, which alone holds
it; arch's `pin` builds one for `Lock::new`.

**Primitive values**

- `Line`: where in the text of a spec a line is: a `position::Line` of that text, which it shows as `arch.spec:2`.
  Asked: `at(text, offset)`, `number()`: that `position::Line`.
- `Name`: what a rule or a layer is called by. Asked: its text.
- `Path`: a place in the repository from the root, its names apart by `/`; the empty path is the root. Asked:
  `directories()` (those it is in, shortest first), `below(directory)`, `join(path)`, `stem()` (the last name less
  its last ending; `.gitignore` has none, `a.tar.gz` gives `a.tar`), `is_root()`.
- `layer::Level`: how general a layer is: `std`, `external`, `domain`, `entrypoint`, the most general first, each
  read from and shown as that word; `UnknownLevel`, a word that is none, says the four. It is the spec's own: a rule
  is given the contract's twin of it.
- `Section`: a kind of line at the top, in the order of the form: languages, rules, scopes, checks, layers.
- `rule::Permission`: what a rule may run: a program and the words its arguments start with, as one text. Asked:
  `read(text)` (none when blank), `lets(program, arguments)`. The host runs a rule's commands by it.
- `Literal`: a KDL string literal: a text between quotes, with `"`, `\`, control characters, line breaks and what
  turns the direction of text escaped, read back as the text it was. Every place that writes a KDL string writes
  one: a module's line, a problem of `arch.accepted`, and the addresses arch's `replace` looks for.

**Entities**

- `Keyword`: a word of the spec's own: `language`, `architect`, `rule`, `ignore`, `tests`, `layer`, `describe`,
  `model`; read from its word (`FromStr`; a word that is none is a check's rule) and shown as it (`Display`). Asked:
  `said_inside()` (in a layer), `section()`. The first word of any line, a rule's name too, is its word.
- `Mistake`: what is wrong in the text of a spec, said where it was found, at a `Line`; a spec is refused at its
  first. Asked: its text, `arch.spec:2: …`. It is an error.
- `layer::Chain`: the address of a layer: the names of layers one inside the other, outermost first; the empty
  chain is the top. Asked: `plus(name)`, `around()` (the chain of the layer around its last), `is_top()`,
  `names()`, its text (`apps/api`); made of names (`FromIterator`).
- A glob (`path::Glob`, of the package `path`): a path of the spec as written; `*` is one name, `**` any number of
  them. Asked: `matches(path)` (all of it, by its text), its text.
- `layer::Claim`: what a layer would claim of a file, were one of its globs to match: the path tried, the
  instance's path, the file's path below it (none when the file is its instance).
- `document::Node`: a line of a spec with what it holds, a view of the KDL library's node and the text it is in, a part
  of the `Document` that gives it. Answers for where a line is and what is in it. Asked: `word()`, `keyword()`,
  `line()`, `written()`, `end()` (where something can come after it), `inside()`, `refuse(message)`, `setting(keep)`
  (the line as a rule reads it, with the lines inside that `keep` keeps); and `read(reader)`: the line with all inside
  it, read by `reader` through `setting`'s questions (one text, texts, a property), and refused for what it leaves
  unread, in `setting`'s words; `read_own(reader)` the same of its own line alone, what is inside it being read apart.
- `Document`: a text read as KDL, every byte kept. Answers for what was written where. Asked: `read(text)` (refused
  at its first mistake, at its line), `nodes()` (the top ones; what is commented out is none), `footer()` (what is
  after the last line), `last(keyword)`, `with_node(text, after)` (§4).
- `layer::Description`: what a layer says of itself, its `describe` line: what it is for, the `Level` it says if any.
  Asked: `read(node)`, `what()`, `level()`.
- `Address`: where any file the spec names is, as written (a URL, or a path from the root), at its `Line`. A
  `language` and an `architect` line are each one; a rule has one. Asked: `read(node)`, its text, `line()`.
- `Module`: a file of code the spec names by where it is, of one of two kinds (§5): a language (its address), a
  rule (its name and address). Answers for its own line. Asked: `keyword()`, `texts()`, `address()`, `anchors()`
  (the keywords after whose last line it goes, in turn), and its line as text: `rule "uses" "<url>"`, each text a
  `Literal`.
- `layer::File`: a file to place, of one of two kinds (§5): `Plain`, or `Stem` (one with the directory of its stem).
  Answers for what may be claimed of it. Asked: `path()`, `stem()` (the directory it is one with, when it is),
  `claim(matches)` (the first of its claims, shortest first, whose path to try `matches`), `within(claim)` (the same
  kind of file at the path below the claim's instance).
- `layer::Instance`: an instance of a layer a file is in: the `Chain` around the layer, the layer's `Name`, the
  instance's `Path` from the root, the level it is. Asked: `chain()`, the layer's chain.
- `layer::Overlap`: a file's `Path`, and two layers beside each other, as `Chain`s, that both claim it.
- `layer::Vacancy`: a layer, as its `Chain`, and one of its `Glob`s where no file is.
- `Layer`: a part of the repository, named. Holds its `Name`, its `Description` if any, the level it is (said, else
  that of the nearest layer around that says one, else none), its `Globs`, the layers inside it (a list of
  `Layer`), its `Line`. Answers for what it claims of a file. Asked: these, `read(node, level around)` (its own line
  and its `describe`, nothing inside), `holding(layers)`, `claim(file)` (the first of the file's claims whose tried
  path one of its globs matches: `file.claim(globs)`).
- `Rule`: what judges checks: the `Name` checks call it by, its `Address`, its `Permission`s. Asked: `read(node)`,
  these, `line()` (its address's), `module()`.
- `Scope`: the files a line of paths names, by its `Globs`, at its `Line`: an `ignore`, a `tests` or an `except` line
  (§5). Asked: `read(node)` (a `tests` line: paths alone), `justified(node)` (an `ignore` or `except` line: one path
  or more, and a reason that is demanded and not kept), `globs()`, `line()`.
- `rule::Check`: a line a rule judges. Holds the rule's `Name`; the line as the rule reads it, a `setting::Setting`,
  less its own `except` lines (the lines inside those stay: they are the rule's); the `Chain` around it; its text as
  written; its `except`s, as `Scope`s; its `Line`. Asked: `read(node, around)`, these.
- `Spec`: what `arch.spec` says, as read; its checks may still call rules it does not declare. Asked:
  `languages()`, `architects()` (each a list of `Address`), `rules()`, `layers()`, `checks()`, `ignores()`, `tests()`,
  `modules()` (the languages', then the rules'), `undeclared()` (the checks whose rule it does not declare),
  `finished()` (itself, refused at the first of those); read from its text (`FromStr`); its file, `arch/arch.spec`.
- `Lock`: what the spec pins: the spec's `hash::Sha256`, and a `DigestMap`. Asked: `new(sha256, digests)`, `spec()`,
  `digests()`, read from its text (`FromStr`, else ``arch.lock does not read: run `linter lock` ``), its text
  (`Display`).
- `Glossary`: what the spec's words mean, as points, kept in the package as the head of `glossary.rs`. Asked:
  `text()`, `about(word)`: the points that write the word in backticks, alone or as it starts a line.

**Collections, maps and indexes**

- `Globs`: the paths of one line. Asked: `read(texts)` (refused with the first that is no glob), `iter()`,
  `holds(path)` (one matches it), `names(path)` (one is that path as written), `unused(paths)` (those that match
  none of them).
- `layer::Files`: files to be placed: all there are, or those below the instances of a layer. Asked: `iter()`,
  `matched_by(glob)` (it matches where a layer could claim one).
- `layer::Places`: where each of some files is in the layers: the `Instance`s it is in, outermost first, by its path.
  Collected from each file with its instances, in any order. Asked: `get(path)` (the instances; nothing for a path that
  is none of the files), `file(path)` (the file as layers see it), `files()` (all of them, for overlaps and
  vacancies). It knows no `Layers`, which use what is in `layer/`: who has them places each file, as the host does.
- `Layers`: layers beside each other, in the order written; a view over a list of `Layer`, made by the spec and,
  inside the crate, of the layers inside one. Asked: `get(chain)`, `place(file)` (its instances), `overlaps(files)`,
  `vacancies(files)`, `all()` (every layer with its chain, each followed by those inside it), `inside(chain)` (the
  chains of those inside one, named from there).
- `Rules`: the rules, in the order written, a list that is its rules. Asked: `add(rule)` (refused: the same name
  twice), `get(name)`, `contains(name)`.
- `DigestMap`: the `hash::Sha256` of what each URL answered, by URL, in the order of the URLs. Asked: `get(url)`,
  `keep(url, digest)` (unless it has one), `iter()`.

**Interfaces**

- `Stored`: a file kept beside the spec in `arch/`: its path, read from its text (`FromStr`) and written as it
  (`Display`). `Lock` is one, and so is arch's `Accepted`; `Arch` reads and saves any of them alike (`read`, `save`).

**Processes, the verbs**

- `text.parse::<Spec>() -> Spec | Mistake`, then, where every check must have its rule, `spec.finished() -> Spec |
  Mistake`.
- `format(text) -> text | Mistake`: the one form. Needs only KDL.
- `add(text, module) -> Already | Now(text) | Mistake`: names a module.

## 2. How the smaller make the larger

```
Spec
├─ Address* (languages, architects)
├─ Rules ─ Rule ─ Name, Address, Permission*
├─ Scope* (ignore, tests) ─ Globs ─ Glob
├─ Check* ─ Name, Setting, Chain ─ Name*; Scope* (except)
├─ Layers ─ Layer ─ Name, Description ─ Level; Level, Globs, Layer*
└─ modules() ─ Module* ─ Keyword
Layers.place(File ─ Path, Claim*) ─ Instance*     Layers.overlaps(Files) ─ Overlap*     Layers.vacancies(Files) ─ Vacancy*
Places ─ Files; Instance*
Document ─ Node ─ Line, Setting        Mistake ─ Line        Lock ─ Sha256, DigestMap        Glossary
```

## 3. The order

Each layer uses only those below it; within a layer, none uses another. What each needs:

| | concept (needs) |
|-|-|
| 0 | Line, Name, Path, Level, Section, Permission, Literal, Stored: none |
| 1 | Mistake (Line); Keyword (Section); Chain (Name); Claim (Path); DigestMap (Sha256); Glossary |
| 2 | Node (Line, Mistake, Keyword); Globs (Glob, Path); File (Claim, Path); Instance (Chain, Name, Path, Level); Overlap (Chain, Path); Vacancy (Chain, Glob); Module (Keyword, Literal); Lock (Sha256, DigestMap, Stored) |
| 3 | Document (Node, Line, Mistake, Keyword); Address (Node, Line, Mistake); Description (Level, Node, Mistake); Files (File, Glob, Path); Scope (Globs, Node, Line, Mistake) |
| 4 | Places (File, Files, Instance); Layer (Name, Description, Level, Globs, File, Claim, Keyword, Node, Mistake, Line); Check (Name, Node, Chain, Scope, Mistake, Line); Rule (Name, Keyword, Address, Permission, Module, Node, Mistake, Line); format (Document, Keyword, Section, Mistake); add (Document, Module, Node, Mistake) |
| 5 | Rules (Rule, Name, Mistake); Layers (Layer, Claim, File, Files, Path, Chain, Instance, Overlap, Vacancy) |
| 6 | Spec (Address, Rules, Rule, Check, Scope, Layer, Layers, Level, Module, Document, Node, Keyword, Chain, Mistake) |

Where a circle threatened, it was cut so:

- A `Layer` reads its own line and its `describe` only; the spec reads the lines inside and gives them to it
  (`holding`), so a layer never needs the checks it holds.
- A `Layer` holds the layers inside as a slice of `Layer`, and knows no `Layers`: who asks wraps that slice in one.
  The tree is one concept nested in itself, not two that need each other.
- A `Keyword` knows its `Section`; the section knows no keyword. `format` asks the keyword.
- A `Mistake` holds its message as text: it names no `Keyword`, no `Node`, nothing of what it is about.
- A `File` gives `Claim`s that hold only paths, and makes the file below one itself (`within`).
- A `Check`, an `Instance`, an `Overlap` and a `Vacancy` know layers by `Chain` or `Name`, never the `Layer`; who
  needs the layer asks `Layers.get(chain)`. A vacancy in `layer/` that held its `Layer` would be in a circle with
  `layer.rs`, which declares both.
- `add` and `format` need only `Document`, never the spec.
- A file that declares modules holds no type those modules use: `layer.rs` and `rule.rs` declare theirs, which use
  their siblings and nothing of them (`Permission` and `Check` know no rule); every other file is beside the others,
  declared by `lib.rs`. `Node` knows no document: `Document` gives nodes, and is beside it.

## 4. The main flows

```
Spec::from_str(text):
    document = Document.read(text)                       -- else Mistake(no KDL, the line of its first mistake)
    spec = Spec::default()
    spec.layers = spec.read(document.nodes(), Chain::top, no level)
read(nodes, around, level) -> list of Layer, those beside each other:
    layers = []
    for node in nodes: match node.keyword():
        model                                    -> refuse(model, not said since 0.1.4)
        in a layer, not keyword.said_inside()    -> refuse(keyword belongs outside every layer)
        layer     -> layer = Layer.read(node, level)
                     inner = read(node.inside(), around.plus(layer.name()), layer.level())
                     add_layer(layers, layer.holding(inner))       -- refused: one of its name beside it
        language  -> add_address(languages, Address.read(node))    -- refused: the same address twice
        architect -> add_address(architects, Address.read(node))   -- refused: the same address twice
        rule      -> rules.add(Rule.read(node))                    -- refused: the same name twice
        ignore    -> ignores += Scope.justified(node)
        tests     -> tests += Scope.read(node)
        describe, in a layer        -> nothing: the layer has read it
        describe (at the top), none -> checks += Check.read(node, around)

Node.read(reader), Node.read_own(reader):
    setting = node.setting(keep all inside, or none)  -- each value, here and inside: refused when no rule reads it
    read = reader(setting)                      -- asks setting: argument(), texts(), property(key); refuses with
                                                -- node.refuse
    setting.unread() ? refuse(it, as setting says it) : read
Address.read(node):     read: setting.argument()                        -- `language` takes one argument, …
Rule.read(node):        read_own: texts, exactly two (else usage); the first no keyword (else a rule named by a
                        word); then each line inside, at its own line (read_run): word `run` (else refuse), read:
                        texts, one or more, none blank (else no command), each a Permission
Scope.read(node):       read: texts; Globs.read else refuse
Scope.justified(node):  read: texts, one at least (else no path); Globs.read else refuse;
                        prop::<Option<String>>("reason"), not blank (else needs a reason)
Layer.read(node, level around):
    read_own: texts: a name, then one path or more (else usage); Globs.read else refuse
    the lines inside of keyword `describe`: a second -> refuse(described twice, at its line); Description.read(first)
    level = description.level() ?? level around
Description.read(node):
    read: texts; last: not blank, no level, else refuse(no text); before it at most one (else usage),
    a Level (else refuse with the four)
Check.read(node, around):
    setting = node.setting(keep: lines inside that are not `except`)
        each argument and property value, here and in every line kept, at any depth: refused when no rule reads it
        a property twice in one line -> refuse(at that line)
    excepts = Scope.justified each line inside of word `except`
    Check(Name(node.word()), setting, around, node.written(), excepts, node.line())
spec.finished():
    first = spec.undeclared().first()
    first ? refuse(first.line(), no rule declared, first.rule()) : spec

Layers.claims(file): each layer, as written, with layer.claim(file), where it claims it
Layers.place(file), around = top, from base = root -> list of Instance, outermost first:
    (layer, claim) = the first of claims(file), else []
    instance = Instance(around, layer.name(), base.join(claim.path), layer.level())
    [instance] + Layers(layer.inner()).place(file.within(claim), around instance.chain(), from instance.path),
    when there is a file below
Layer.claim(file):  file.claim(what its globs hold): the first of file.claims() whose `tried` they hold
File.claims():
    each directory d of path:  Claim(tried d, path d, below path.below(d))
    a Stem file:               Claim(tried stem, path stem, below none)
    the file itself:           Claim(tried path, path Stem ? stem : path, below none)    -- an empty path has none

Layers.overlaps(files), around = top:
    for each file: claims(file)
        two or more -> Overlap(file's path, around.plus(first), around.plus(second)); this file is done
        one, with a file below -> Layers(its inner()).overlaps of that file, around.plus(its name)
Layers.vacancies(files), around = top:
    for layer in layers, as written:
        each glob of layer that files.matched_by() not -> Vacancy(around.plus(layer's name), glob)
        claimed = files with layer.claim(file)              -- the layer as if alone: what a sibling holds counts
        claimed not empty -> Layers(layer.inner()).vacancies(Files(file.within(claim) for each, when there is one)),
                             around.plus(layer's name)
Layers.all(), around = top: each layer, as written: (around.plus(name), layer), then Layers(inner).all() around that
Layers.inside(chain): chain.is_top() ? all() : that of the layers get(chain) holds inside, else []; their chains
Layers.get(chain):    walk down the names, each found among the layers of the one before

add(text, module):
    document = Document.read(text)                      -- else Mistake(no KDL)
    a top node of keyword module.keyword() whose setting's texts are exactly module.texts() -> Already
    anchor = document.last(keyword) for the first keyword of module.anchors() that has one, else none
    (new, line) = document.with_node(module's line, after = anchor)
    Document.read(new) has such a node ? Now(new) : refuse(line, no place for module's line)
Document.with_node(text, after):
    none:     text and a line break, before the first byte; it is on line 1
    a node:   at node.end(): its end, after what it holds and its `\` lines; past a comment at the end of its line,
              when only that is left there. A line break, then the text. Every other byte as it was.

format(text):
    document = Document.read(text)                      -- else Mistake(no KDL)
    the text above the first node, up to its last blank line, is the header; the rest of it is above the first node
    each top node with its section (its keyword?.section() ?? checks) and what is above it; sorted stably by section
    Form.comments(header, then a blank line owed)
    each: a blank line owed when its section is not that of the one before; Form.node(it, above, depth 0)
    Form.comments(document.footer()); what is written, or one line break when nothing is
Form.node(node, above, depth):
    Form.comments(above, depth): each comment a line, depth × 4 spaces in; a blank line among or after them is owed
    head, started as a line: the word and the entries as written (name=value), one space apart; before the first
        that would not fit in 120 columns with " \" after it, " \" and a new line four spaces further in
    the lines inside written on one line, with no comment at any depth, and all of it within 120 columns:
        head " { " the lines inside, as written, apart by "; " " }"
    no line inside, but braces: head " {}"
    else head " {", each inside by Form.node(depth + 1), the comments after them; what is owed is dropped; "}"
        depth × 4 spaces in
    a comment at the end of the line, after its terminator, stays there; then a line break
Form.start(line):  a blank line first when one is owed, but at the start of all or right after "{"; then nothing is

Lock.text():  "# Written by `linter lock`." and its TOML: spec = digest; [modules] url = digest, by url sorted
Lock.read(text):  TOML of exactly `spec`, a Sha256, and an optional [modules] of URL = Sha256; else unreadable
Glossary.about(word):  points = those that have `word` in backticks, alone or as it starts one; none -> nothing
                       else "`word` is a word of arch.spec itself; …" , a blank line, and the points, as written
```

## 5. The kinds

- **`Module`**: all have a keyword, texts, a line made of them, and anchors. `Language`: texts (address), anchors
  [`language`]. `Rule`: texts (name, address), anchors [`rule`, `language`]. One more is a case with its keyword,
  texts and anchors; `add` does not change.
- **`File`**: all give their directories, then themselves. `Plain` is its own instance; `Stem` is also the directory
  of its stem, before itself, and its instance as itself is the stem. One more is a case with its `claims()`.
- **`Scope`**: all hold `Globs` and a `Line`, asked the same. `ignore` (top, a path and a reason): not looked at.
  `tests` (top, no reason, no path needed): more test code. `except` (in a check, a path and a reason): where the
  check does not hold. One more is a line of `Spec.read` (or of `Check.read`) that calls the reader it needs.
- **`Keyword`**: each says whether it is said in a layer and its `Section`: `language` → languages; `rule`, `architect`
  → rules; `tests`, `ignore` → scopes; `layer` (also in layers) → layers; `describe` (in layers), `model` (nowhere) →
  checks. One more keyword is a case with these two, and a line in `Spec.read` that calls its reader; the form does
  not change.
- **`Stored`**: `Lock` (`arch/arch.lock`) and arch's `Accepted` (`arch/arch.accepted`). One more is a type with its
  path, `FromStr` and `Display`.
- **What a mistake says**: each is written where it is refused. `setting`'s, for a line of the spec's own read through
  it: one text, a text where one is found, a property not read or of another kind, a line inside not read. The spec's
  own: no KDL; `model`, not said since 0.1.4; a keyword that belongs outside every layer; a line not as its keyword
  takes it (its usage); no path; no reason (blank or missing); no glob; no command (blank or missing); a line inside a
  rule that is not `run`; a rule named by a keyword; no text of what a layer is for; no level, with the four; twice (a
  language or an architect, a rule, a layer beside another, `describe`, a property); `#null`; a number past 64 bits,
  `#inf`, `#nan`; a type annotation; no place for a module's line; no rule declared: ``no `rule "<name>" "<url>"` is
  declared: linter add <name>``.

## Decided

- `model` anywhere is refused when read; in the form it is among the checks.
- `describe` at the top is read as a check, which names a rule nobody declares: refused when the spec is finished, not
  when it is read, as before this design. The requirements say `describe` is said in a layer, and that any other word is
  a check; what is at the top they leave open, and the code answered so already.
- Rules and architects are one section of the form, as written among themselves.
- The lines inside a layer keep their order in the form; only the top goes by section.
- A name is any text, blank too; an address is any text, kept as written: the requirements refuse neither, and the
  code never did. Which address is a URL to pin is said by who downloads it (`download`, the crate), in one place.
- A glob is refused when `globset` refuses it (a `**` that is not a whole name, an unclosed `[`); `*` never
  crosses `/`.
- A path is among the paths of a line when a glob matches the path itself; a glob matches none of the paths
  given when it matches none of them so.
- A layer that says no level, with none around that says one, has none.
- `except` lines are taken from the check alone, not from the lines inside it. Their paths are matched against paths
  from the root, as the host has always matched them.
- A fraction is read as a 64-bit float; `#inf`, `#nan`, a number past 64 bits and a type annotation are refused, as
  values a rule cannot read. They are refused so in a line of the spec's own too, which is made a `Setting` as a
  check is: `#null` there says nothing, a property written twice is said twice.
- `run "a b c"` is one permission: program `a`, arguments starting `b c`; `run "a" "b"` is two.
- The mistake of something twice is at the line of the second; one in a value, at the line of the node it is in;
  one in an `except` or a `run`, at that line.
- The reason of an `ignore` or `except` is demanded, and not kept: nobody asks for it, and the requirements give
  each back with its paths and line.
- Only the first overlap of a file is told.
- Inside a layer, the files that count for its inner paths are those it claims as if alone, each below its instance.
  A layer that claims files only as themselves tells its inner paths; one that claims none does not.
- `add` reads only KDL, like `format`. A module is named already by a top line of its keyword with exactly its texts as
  arguments. Where more follows the anchor on its line (`rule "a" "a.wasm"; a`), the new line goes right after the
  anchor, and what followed stays after it on the new line. Where the new text has no such line at that place, it is
  refused, at the line it was written on: `` arch.spec:3: no place for `…`: write it where modules are named ``.
- In the form, a comment inside a line, between its values, is not kept: the values are written as written, one
  space apart. A `/-` line is a comment above the line after it; the ` \` already written are not kept but laid out
  again; columns are counted in bytes, and a value wider than 120 alone stays on its line.
- The lock read is exactly `spec` and an optional `[modules]` of URL to digest; the first line is written, not
  demanded. The digests, the spec's too, are given. Its modules are written in the order of their URLs' texts.

## Departed

What the design said, and the code does not, and why:

- **Modules of concepts** (`text`, `kdl`, `path`, `layer`, `spec`, `form`, `add`, `lock`, `words`): the crate is flat,
  but for `layer::` and `rule::`, the namespaces of what is of a layer and of a rule. A directory of one file is
  refused (`tree`): `Node` is beside `Document`, and `DigestMap` is in `lock.rs`, not each in a directory of
  its own. A module file that holds a type its children use is in a circle with them
  (`cycles "files"`), and a type named as its module (`path/path.rs`) is refused by the compiler's lints: so `Layer`
  is in `layer.rs` with its namespace, and `Layers`, which uses a layer, is beside it, not in it.
- **`Draft`, and a `Spec` made of it**: one `Spec`. `Draft` named a manner of reading, not a thing: what is read is
  the spec, and whether every check calls a rule it declares is a question of it (`undeclared()`) and a step who
  needs it takes (`finished()`). A spec is no longer a type apart from an unfinished one: who must refuse asks.
- **`Url`, and `Source` of two kinds**: one text, an `Address`. Nothing here, and none of the crate's users, asks
  which kind an address is; `download` decides which are downloaded, by its own test.
- **`Language`, `Architect`**: each is an `Address`, as is a rule's module: they were the same two fields and the same
  reader. An architect's file is no module, and its address is an `Address` all the same: it is written and read
  as a language's is, and nothing asks it apart. **`Ignore`, `Tests`, `Except`**: each is a `Scope`, with two readers,
  as nobody asks a reason.
- **`Name.read` refusing a blank name, `Globs.read` refusing what `globset` takes, `Globs.holds` also matching
  a directory the path is in, `Tests` needing a path, `describe` refused at the top**: each was the design deciding
  what the requirements left open, where the code answered otherwise; the code's answer stays (see Decided).
- **`Check` holds its `Node`**: it holds the `setting::Setting` made of it, which is what its rule is given and what
  the host sends; a `Node` is a view of a text, and a check outlives the text.
- **`Node.comments_above`, `end_comment`, `close_comment`, `inline`, `Document.header`, `blank_before`**: the form
  asks them of the KDL library's node in `form.rs`, as `Form` writes. These are asked by the form alone.
- **`Node.read(keep, reader)`**: two readers, `read` (all inside) and `read_own` (its own line alone), as a
  function that keeps all or none at every place but one was a mode; a check, which keeps all but its excepts, asks
  `setting(keep)`. **`File.claims()`** is the file's own; who asks gives `claim` what a path must match.
- **`Lock.of`**: `Lock::new`. **`Glossary` is the head of `glossary.rs`**, as `about.rs` was; a point is its text.
- **`add` between two line breaks where more follows the anchor on its line**: the code puts the line after the
  anchor, before what followed, which reads the same; it did so before.
- **`Stored`, `DigestMap`, `Literal`, `Vacancy`, `Claim`** were not designed: the reviewers asked for one interface of
  the files of `arch/`, a map of digests is named by what it holds, a text written into KDL has one writer (the KDL
  library's own writes a text that could be a name bare, `rule uses …`, and a NUL as itself, which KDL refuses), a path
  of a layer where no file is is a thing its users hold, and what a layer may claim of a file is not yet the `Instance`
  it is in. **`Keyword`** was the design's `Word`: the first word of any line, a rule's name too, is a word.
  **`Address`** was its `Source`, which in this crate was read as the spec's own text.
- **`Digest`**: a SHA-256 is `hash::Sha256`, which arch hands the cache and the pins as it is; two types
  of one thing were turned into each other through their text. In a lock it is 64 lower-case hex digits, written and
  read so, as before: `Sha256` deserializes only as it serializes, while its `FromStr` reads either case, for a
  language's definition and the cache, which others write.
