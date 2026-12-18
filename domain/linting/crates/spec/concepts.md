# Concepts: arch.spec, read

Made from `requirements.md` alone. KDL is read and written by a KDL library that keeps every byte (spaces, comments,
`\`), the lock's TOML by a TOML library: neither is written here.

## 1. The concepts

**Primitive values**

- `Line`: where in a text a line is, counted from 1. Asked: its number.
- `Name`: what a rule or a layer is called by, a text that is not blank. Asked: `read(text)` (none when blank), its
  text.
- `Path`: a place in the repository from the root, its names apart by `/`; the empty path is the root. Asked:
  `directories()` (those it is in, shortest first), `below(path)`, `join(path)`, `stem()` (the last name less its last
  ending; `.gitignore` has none, `a.tar.gz` gives `a.tar`).
- `Url`: where a module is on the network, a text that starts with a scheme and `://`. Asked: `read(text)`, its text.
- `Level`: how general a layer is: `std`, `external`, `domain`, `entrypoint`, the most general first. Asked:
  `read(word)` (none for another word).
- `Section`: a kind of line at the top, in the order of the form: languages, rules, paths, checks, layers.
- `Value`: what a check's line gives its rule: a text, a whole number in 64 bits, a 64-bit fraction, `#true`,
  `#false`. Asked: `read(kdl value)` (none for `#null`, `#inf`, `#nan`, a number past 64 bits, a type annotation).
- `Command`: what a rule may run: a program and what its arguments start with, the text of a `run` split at spaces.
  Asked: `read(text)` (none when blank).
- `Digest`: a SHA-256, written as 64 lowercase hex digits.
- `Point`: one point of what the spec's words mean. Asked: `speaks_of(word)`: one of its backtick spans is the word,
  or starts with it and a space.

**Entities**

- `Word`: a word of the spec's own: `language`, `architect`, `rule`, `ignore`, `tests`, `layer`, `describe`, `model`.
  Answers for where it is said and its `Section` (§5). Asked: `of(text)` (none: the text is a check's rule),
  `said_at_top()`, `said_in_layer()`, `section()`.
- `Location`: where a module's file is, of one of two kinds (§5): a `Url`, a `Path` from the root. Asked:
  `read(text)` (none when it is neither).
- `Chain`: the names of layers one inside the other, outermost first; the empty chain is the top. Asked: `plus(name)`,
  `names()`.
- `Pattern`: a path of the spec as written; `*` is one name, `**` any number of them. Answers for which paths it
  matches. Asked: `read(text)` (none when no pattern), `matches(path)` (the whole path), `is_name()` (no `*`), its text.
- `Instance`: where a layer would hold a file: the path tried against its patterns, the instance's path, the file's
  path below it (none when the file is its instance).
- `Node` (KDL): a line of the text with what it holds: its word, arguments, properties in order, the nodes inside,
  its text as written, its `Line`, its comments. Answers for what a line says. Asked: all these, `less(nodes)`,
  `inline()` (the nodes inside were written on its line), `comments_above()`, `end_comment()`, `close_comment()`.
- `Refusal`: why a spec does not read, at a `Line`. Holds the line and one reason (§5); a reason names the words and
  names it is about as texts. Asked: `text()`, `arch.spec:2: …`.
- `Description`: what a layer says of itself, its `describe` line: what it is for, the `Level` it says if any.
  Asked: `read(node)`.
- `Document` (KDL): a text read as KDL, every byte kept. Answers for what was written where. Asked: `read(text)`
  (refused at its first mistake with its `Line`), `nodes()` (the top ones; what is commented out is none),
  `last(word)`, `header()` (a comment at the top, apart from the first line by a blank line), `footer()` (a comment
  after the last line), `blank_before(node)`, `with_line(text, after)` (§4).
- `Module`: a file of code the spec names by where it is, of one of two kinds (§5): a language, a rule. Answers for
  its own line. Asked: `word()`, `texts()`, `line()` (`rule "uses" "<url>"`), `anchors()` (the words after whose last
  line it goes, in turn).
- `File`: a file to place, of one of two kinds (§5): `Plain`, or `Stem` (one with the directory of its stem). Answers
  for where it may be held. Asked: `path()`, `instances()` (shortest first), `within(instance)` (the same kind of file
  at the path below the instance).
- `Place`: a layer a file is in: its name, the instance's `Path` from the root, the level it is.
- `Overlap`: a file's `Path` and two layers beside each other, as `Chain`s, that both claim it.
- `Unmatched`: a layer, as a `Chain`, and one of its `Pattern`s that claims no file.
- `Layer`: a part of the repository, named. Holds its `Name`, its `Description` if any, the level it is (said, else
  that of the nearest layer around that says one, else none), its `Pattern`s in order, the layers inside it (a list
  of `Layer`), its `Line`. Answers for which instance of a file it claims. Asked: these, `read(node, level around)`
  (its own line and its `describe`, nothing inside), `holding(layers)`, `claim(file)` (the first of the file's
  instances that one of its patterns matches).
- `Language`, `Architect`: a `Location` and a `Line`. Asked: `read(node)`; `Language.module()`.
- `Rule`: what judges checks: the `Name` checks call it by, a `Location`, its `Command`s, a `Line`. Asked:
  `read(node)`, `module()`.
- `Ignore`, `Tests`, `Except`: a line of paths (§5). Hold `Patterns`, a `Line`, and a reason but for `Tests`. Asked:
  `read(node)`, these.
- `Check`: a line a rule judges. Holds the rule's `Name`; its `Node` less its own `except` lines (the lines inside
  those stay: they are the rule's); the `Chain` around it; its text as written; its `Except`s; its `Line`. Asked:
  `read(node, around)`, these.
- `Draft`: a spec as read, before its checks are matched to rules. Asked: `languages()`, `architects()`, `rules()`,
  `layers()`, `checks()`, `ignores()`, `tests()`, `modules()` (the languages', then the rules'), `undeclared()`.
- `Spec`: a draft whose every check names a rule it declares. Asked: `of(draft)` (§4), and as the draft but
  `undeclared()`.
- `Lock`: what the spec pins: the spec's `Digest`, and that of each `Url`. Asked: `of(digest, digests by url)`,
  `read(text)` (else `Unreadable`: ``arch.lock does not read: run `linter lock` ``), `text()`.
- `Glossary`: what the spec's words mean, as points, kept in the package. Asked: `text()`, `about(word)`.

**Collections, maps and indexes**

- `Patterns`: the paths of one line. Asked: `holds(path)` (one matches the path or a directory it is in),
  `names(path)` (one is that path, not a pattern), `unmatched(paths)` (those, as written, that hold none of them).
  The paths are from the root at the top, from the instance around in a layer: the asker gives them so
  (`Path.below(place.instance)`).
- `Files`: all the files there are. Asked: each, `matched_by(pattern)` (the pattern matches an instance of one).
- `Layers`: layers beside each other, in the order written; a view over any list of `Layer`. Asked: `find(name)`,
  `place(file)`, `overlaps(files)`, `unmatched(files)`, `inside(chain)`.
- `Rules`: the rules by name, in the order written. Asked: `add(rule)` (refused: the same name twice), `get(name)`,
  `contains(name)`.
- `Checks`: the checks, in the order written. Asked: `undeclared(rules)`, those whose rule `rules` does not contain.

**Processes, the verbs**

- `read(text) -> Draft | Refusal`, then `Spec.of(draft) -> Spec | Refusal`.
- `format(text) -> text | Refusal`: the one form. Needs only KDL.
- `add(text, module) -> Already | Added(text) | NoPlace | Refusal`: names a module.

## 2. How the smaller make the larger

```
Spec ─ Draft
       ├─ Language*, Architect* ─ Location ─ Url | Path
       ├─ Rules ─ Rule ─ Name, Location, Command*, Line
       ├─ Ignore*, Tests* ─ Patterns ─ Pattern ─ Path
       ├─ Checks ─ Check ─ Name, Node ─ Node*; Chain ─ Name*; Except* ─ Patterns
       ├─ Layers ─ Layer ─ Name, Description ─ Level; Level, Pattern*, Layer*
       └─ modules() ─ Module* ─ Word, Name, Location
Layers.place(File ─ Path, Instance*) ─ Place*     Layers.overlaps(Files) ─ Overlap     Layers.unmatched(Files) ─ Unmatched
Document ─ Node ─ Line        Refusal ─ Line        Lock ─ Digest, Url        Glossary ─ Point
```

## 3. The order

Each layer uses only those below it; within a layer, none uses another. What each needs:

| | concept (needs) |
|-|-|
| 0 | Line, Name, Path, Url, Level, Section, Value, Command, Digest, Point: none |
| 1 | Word (Section); Location (Url, Path); Chain (Name); Pattern (Path); Instance (Path); Node (Line); Refusal (Line, Name); Lock (Digest, Url); Glossary (Point) |
| 2 | Description (Level, Node, Refusal); Document (Node, Line, Refusal); Module (Word, Name, Location); File (Path, Instance); Patterns (Pattern, Path); Place (Name, Path, Level); Overlap (Path, Chain); Unmatched (Chain, Pattern) |
| 3 | Layer (Name, Description, Level, Pattern, File, Instance, Node, Refusal, Line); Files (File, Pattern); Language, Architect (Location, Module, Node, Refusal, Line); Rule (Name, Word, Location, Command, Module, Node, Refusal, Line); Ignore, Tests, Except (Patterns, Pattern, Node, Refusal, Line); format (Document, Node, Word, Section, Refusal); add (Document, Module, Refusal) |
| 4 | Layers (Layer, File, Files, Instance, Place, Overlap, Unmatched, Chain, Path); Rules (Rule, Name, Refusal); Check (Name, Node, Value, Chain, Except, Refusal, Line) |
| 5 | Checks (Check, Rules) |
| 6 | Draft (Language, Architect, Rules, Checks, Check, Ignore, Tests, Layer, Layers, Module, Refusal); read (Document, Word, Chain, Level, Language, Architect, Rule, Ignore, Tests, Layer, Layers, Check, Draft, Refusal) |
| 7 | Spec (Draft, Checks, Rules, Refusal) |

Where a circle threatened, it was cut so:

- A `Layer` reads its own line and its `describe` only; `read` reads the lines inside and gives them to it
  (`holding`), so a layer never needs the checks it holds.
- A `Spec` is made of a draft (`Spec.of`); the draft does not know the spec.
- A `Word` knows its `Section`; the section knows no word.
- A `Refusal` names words and names as texts, never the `Word`.
- A `File` gives `Instance`s that hold only paths, and `Layers` makes the file below (`within`).
- A `Layer` holds the layers inside as a list of `Layer`, and `Layers` is a view over such a list: the tree is one
  concept nested in itself, not two that need each other.
- A `Check`, a `Place`, an `Overlap` and an `Unmatched` know layers by `Chain`, never the `Layer`.
- `add` and `format` need only `Document`, never `read`.

Modules: `text` (Line, Name, Refusal), `kdl` (Value, Node, Document), `path` (Path, Pattern, Patterns, Instance,
File, Files), `layer` (Level, Chain, Description, Layer, Layers, Place, Overlap, Unmatched), `spec` (Section, Word,
Url, Location, Command, Module, Language, Architect, Rule, Rules, Ignore, Tests, Except, Check, Checks, Draft, Spec,
read), `form` (format), `add`, `lock` (Digest, Lock), `words` (Point, Glossary). `kdl` uses `text`; `layer` uses
`text`, `kdl`, `path`; `spec` uses `text`, `kdl`, `path`, `layer`; `form` and `add` use `text`, `kdl`, `spec`;
`lock` uses `spec`; `text`, `path` and `words` use none. No circle.

## 4. The main flows

```
read(text):
    document = Document.read(text)                       -- else Refusal(no KDL, the line of its first mistake)
    draft = Draft()
    draft.layers = read_lines(document.nodes(), Chain.top, no level, draft)
    return draft
read_lines(nodes, around, level, draft) -> list of Layer:
    layers = []
    for node in nodes:
        word = Word.of(node.word())
        none                                  -> draft.add_check(Check.read(node, around))
        around is top, not word.said_at_top() -> refuse(node.line(), word: not said since 0.1.4 | said in a layer)
        in a layer, not word.said_in_layer()  -> refuse(node.line(), word: not said since 0.1.4 | belongs outside every layer)
        language  -> draft.add_language(Language.read(node))      -- refused: the same location twice
        architect -> draft.add_architect(Architect.read(node))    -- refused: the same location twice
        rule      -> draft.rules().add(Rule.read(node))           -- refused: the same name twice
        ignore    -> draft.add_ignore(Ignore.read(node))
        tests     -> draft.add_tests(Tests.read(node))
        layer     -> layer = Layer.read(node, level)
                     Layers(layers).find(layer.name()) -> refuse(node.line(), layer twice)
                     inner = read_lines(node.children() less `describe`, around.plus(layer.name()), layer.level(), draft)
                     layers += layer.holding(inner)
    return layers

Language.read(node), Architect.read(node):
    one argument, a text; no property; no line inside   -- else refuse: argument more, property, line inside, missing
    Location.read(text) else refuse(no path)
Rule.read(node):
    two arguments, texts; no property
    name = Name.read(first) else refuse(blank);  Word.of(name) -> refuse(a rule named by a word)
    location = Location.read(second) else refuse(no path)
    each line inside: word `run` else refuse(line inside); one argument or more, no property, nothing inside;
                      each Command.read(text) else refuse(blank)
Ignore.read(node), Except.read(node), Tests.read(node):
    one argument or more, each Pattern.read(text) else refuse(no pattern); no line inside
    Ignore, Except: the property `reason`, a text not blank, and no other;  Tests: no property
Layer.read(node, level around):
    name = Name.read(first argument) else refuse(blank); one more argument or more, each Pattern.read else refuse
    no property; the lines inside of word `describe`: at most one (else refuse twice), Description.read(it)
    level = description.level() ?? level around
Description.read(node):
    one argument or two; no property; nothing inside
    last: a text, not blank, Level.read(last) is none   -- else refuse(no text)
    first of two: Level.read(it)                        -- else refuse(no level: std, external, domain, entrypoint)
Check.read(node, around):
    for n in node and every node inside it, at any depth:
        each argument and property value: Value.read(it) else refuse(n.line(), #null | number | annotation)
        a property name twice in n -> refuse(n.line(), property twice)
    excepts = Except.read each line inside node of word `except`
    Check(Name(node.word()), node.less(those lines), around, node.text(), excepts, node.line())
Spec.of(draft):
    first = draft.checks().undeclared(draft.rules()).first()
    first ? refuse(first.line(), no rule declared, first.rule()) : Spec(draft)

Layers.place(file, base = root) -> list of Place, outermost first:
    for layer in layers, as written:
        instance = layer.claim(file) else next
        place = Place(layer.name(), base.join(instance.path), layer.level())
        instance.below ? return [place] + Layers(layer.inner()).place(file.within(instance), place.instance)
                       : return [place]
    return []                                           -- ends: the path below is shorter than the file's
Layer.claim(file):  first instance of file.instances() whose `tried` one of the patterns matches()
File.instances():
    each directory d of path:  Instance(tried d, path d, below path.below(d))
    a Stem file:               Instance(tried stem, path stem, below none)
    the file itself:           Instance(tried path, path Stem ? stem : path, below none)    -- an empty path has none

Layers.overlaps(files, around = top):
    for file in files: claims = layers, as written, with layer.claim(file)
        two or more -> Overlap(file's path from the root, around.plus(first), around.plus(second)); this file is done
        one, with a path below -> Layers(its inner()).overlaps([file.within(instance)], around.plus(its name))
Layers.unmatched(files, around = top):
    for layer in layers, as written:
        each pattern of layer, files.matched_by(pattern) false -> Unmatched(around.plus(layer.name()), pattern)
        claimed = files with layer.claim(file)            -- the layer as if alone: what a sibling holds counts
        claimed not empty -> Layers(layer.inner()).unmatched(Files(file.within(instance) for those with a path
                             below), around.plus(layer.name()))
Layers.inside(chain) -> list of Chain, named from the chain:
    layers = self; for name in chain.names(): layers = Layers(layers.find(name).inner()), else return []
    each layer of layers, as written: Chain(name), then those inside it, each after `name/`

Patterns.holds(path):    path.directories() + [path], one matched by a pattern
Patterns.names(path):    a pattern is_name() whose text is path
Patterns.unmatched(paths): patterns p with no path of paths that Patterns([p]).holds(path)

add(text, module):
    document = Document.read(text)                      -- else Refusal(no KDL)
    a top node of word module.word() and arguments exactly module.texts() -> Already
    anchor = document.last(word) for the first word of module.anchors() that has one, else none
    new = document.with_line(module.line(), after = anchor)
    Document.read(new) has, at that place, a top node of module.word() and module.texts() ? Added(new)
                                                                                           : NoPlace(module.line())
Document.with_line(line, after):
    none:            line and a line break, before the first byte
    a node:          at its end (after what it holds, its `\` lines and its end comment), a line break and line;
                     where more follows it on its line, right after its `;`, between two line breaks
    every other byte as it was

format(text):
    document = Document.read(text)                      -- else Refusal(no KDL)
    document.header(), then a blank line
    the top nodes by section, in Section order, as written within one; one blank line between sections
        section(node) = Word.of(node.word())?.section() ?? checks
    write(each, depth 0); a blank line before one where document.blank_before(it), not the first of its section
    document.footer(); one line break at the end
write(node, depth):
    node.comments_above(), each on its own line, depth × 4 spaces in
    head: node.word() and its values as written, one space apart, depth × 4 spaces in; before the first value that
          would not fit in 120 columns with " \" after it, " \" and a new line four spaces further in
    nothing inside:  head, node.end_comment()
    node.inline(), no comment at any depth inside, all of it within 120 columns:
                     head "{ " the lines inside, as written apart by "; " " }", node.end_comment()
    else:            head "{", node.end_comment(); write(each inside, depth + 1), a blank line before one where
                     document.blank_before(it), but the first; "}" depth × 4 spaces in, node.close_comment()

Lock.of(spec digest, digests by url).text():
    "# Written by `linter lock`."; spec = digest; [modules] url = digest, by url sorted, absent when none
Lock.read(text):  TOML of exactly `spec`, a Digest, and an optional [modules] of Url = Digest; else Unreadable
Glossary.about(word):  points = those that speaks_of(word); none -> nothing
                       else "`word` is a word of arch.spec." and the points, as written
```

## 5. The kinds

- **`Module`**: all have a word, texts, a line made of them, and anchors. `Language`: texts (location), anchors
  [`language`]. `Rule`: texts (name, location), anchors [`rule`, `language`]. One more is a kind with its word, texts
  and anchors; `add` does not change.
- **`File`**: all give their directories, then themselves. `Plain` is its own instance; `Stem` is also the directory
  of its stem, before itself, and its instance as itself is the stem. One more is a kind with its `instances()`.
- **Lines of paths**: all hold `Patterns` and a `Line`, asked the same. `Ignore` (top, a reason): not looked at.
  `Tests` (top, no reason): more test code. `Except` (in a check, a reason, paths from its instance): where the check
  does not hold. One more holds `Patterns`, its reader, and says where it is said.
- **`Word`**: each says where it is said and its `Section`: `language` (top) → languages; `rule`, `architect` (top)
  → rules; `tests`, `ignore` (top) → paths; `layer` (top, layer) → layers; `describe` (layer), `model` (nowhere) →
  checks. One more word is a variant with these two, and a line in `read_lines` that calls its reader; the form does
  not change.
- **`Location`**: `Url` is pinned in the lock; `Path` is in the repository and is not.
- **`Refusal`**: its reasons: no KDL; `model`, not said since 0.1.4; a word that belongs outside every layer; a word
  said in a layer; a property, an argument more, a line inside, a type annotation, not read; something missing (an
  argument, a path, a reason); blank (a name, a reason, a command, what a layer is for); twice (a language, an
  architect, a rule, a layer beside another, `describe`, a property); a rule named by a word; no level, with the four;
  no text; `#null`; a number past 64 bits, `#inf`, `#nan`; no pattern; no path; no rule declared:
  `no rule "<name>" "<url>" is declared: linter add <name>`.

## Decided

- `describe` at the top and `model` anywhere are refused when read; in the form they are among the checks.
- Rules and architects are one section of the form, as written among themselves.
- The lines inside a layer keep their order in the form; only the top goes by section.
- A text is a `Url` when it starts with a scheme and `://`; else it must be a `Path` from the root (no `/` first,
  no `.` or `..`, no empty name), or is refused.
- A pattern is refused when empty, starting or ending with `/`, with an empty name, `.` or `..`, a `\`, or `**`
  that is not a whole name.
- A path is among the paths of a line when a pattern matches it or a directory it is in; a pattern matches none of
  the paths given when it holds none of them so.
- A layer that says no level, with none around that says one, has none.
- `except` lines are taken from the check alone, not from the lines inside it.
- A fraction is read as a 64-bit float; `#inf`, `#nan`, a number past 64 bits and a type annotation are refused.
- `run "a b c"` is one command: program `a`, arguments starting `b c`; `run "a" "b"` is two.
- A refusal of something twice names the line of the second; one about a value, the line of the node it is in.
- Only the first overlap of a file is told.
- Inside a layer, the files that count for its inner paths are those it claims as if alone, each below its instance.
  A layer that claims files only as themselves tells its inner paths; one that claims none does not.
- `add` reads only KDL, like `format`. A module is named already by a top line of its word with exactly its texts as
  arguments. Where the new text is no KDL, or has no such line at that place, it is `NoPlace`:
  `arch.spec has no place for <its line>: write it where modules are named`. A line break written is `\n`.
- In the form, a comment inside a line, between its values, stays among them as written; a `/-` line is a comment
  above the line after it; the ` \` already written are not kept but laid out again; columns are counted in
  characters, and a value wider than 120 alone stays on its line.
- The lock read is exactly `spec` and an optional `[modules]` of URL to digest; the first line is written, not
  demanded. The digests, the spec's too, are given. Its modules are written in the order of their URLs' texts, so
  the same modules always write the same lock.
