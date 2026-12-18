# Concepts: text as code writes it

## 1. The concepts

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| words | the words of a name | where a name is cut, and that each word is small | — | `words(name)` → the words, in order | — |
| Case | one of the five ways a spec writes names | how a name is written in it, and whether one is | which of the five | `of(name)`, `is(name)`, read by its name | words |
| names | the names written in a text | which characters may be in a name, and where each name starts | — | `is_letter(c)`, `names(text)` → each name with where it starts | — |
| says | a term said in a text by itself | that no character of a name touches it | — | `says(text, term)` | names |
| parts | a text cut outside its groups | at which marks a text parts | — | `parts(text, [open, next, close])` → the parts | — |
| starts | a name inside another | where a qualified name's outer ends | — | `starts(text, name, separator)` | — |

It is a package of its own, beside the standard library, as it knows nothing of a spec or a rule: Go's `strings` and
Rust's `str` draw its boundary. Paths are not in it (relative-path has them), nor the spec's patterns (sdk has them).

## 2. How the smaller make the larger

`Case` writes a name from its `words`; `says` asks `is_letter` of the characters around a term.

## 3. The order

| Layer | Modules | Uses |
|---|---|---|
| 0 | `words`, `names`, `starts`, `parts` | nothing |
| 1 | `case`, `says` | `words`; `names` |

## 4. Main flows

```
words(name):     cut at each character that is no letter or digit, before a capital after no capital, and
                 before the last capital of a run when a small letter follows; each piece in small letters
Case.of(name):   the words of name, joined as the case joins them
Case.is(name):   each character as the case allows, and its first letter as the case asks
says(text, term): some place of term in text with no letter, digit or `_` right before or after it
names(text):     from each character that may be in a name after one that may not, to the next that may not
starts(text, name, separator): name is not empty, and text is name or starts with name and separator
parts(text, [open, next, close]): text cut at each next where as many opens as closes are before it
```

## 5. Where the cases differ

`Case` is five: snake, kebab and upper join by a mark, camel and pascal by a capital; each holds and writes in its
own arm of one `match`.
