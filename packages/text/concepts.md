# Concepts: text as code writes it

`text` is what the standard library's `str` would have, and has not, for text as code writes it. Its boundary is
that of Go's `strings` and Rust's `str`: it takes and gives text, and knows nothing of a spec, a rule or a language.
Paths are not in it (relative-path has them), nor the spec's patterns (`sdk::name` has them), nor a file's doc
(syn reads it, in `sdk::about`). Where in a text something is, as Go's `text/scanner` counts it, is: a `Line`.
Every concept is a function of text, or a value read from it; none holds state.

## 1. The concepts

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| `words` | the words of a name | where a name is cut, and that each word is small | — | `words(name)` → the words, in order | — |
| `Case` | one of the five ways a spec writes names | how a name is written in it, and whether one is | which of the five | `write(name)`, `holds(name)`; read by its name, as text or by serde | `words` |
| `UnknownCase` | a name of a case that none has | how its refusal is told | the name given | shown with the five listed | `Case`'s names |
| `names` | the names written in a text | which characters may be in a name, and where each name starts | — | `is_letter(c)`; `names(text)` → each name with where it starts | — |
| `says` | a term said in a text by itself | that no character of a name touches it | — | `says(text, term)` | `is_letter` |
| `starts` | a name inside another | where a qualified name's outer ends | — | `starts(text, name, separator)` | — |
| `Line` | a line of a text, counted from 1 | that it counts from 1, and is told as its number | the number | made from and turned into a `u32`; shown and sent as it | — |
| `parts` | a text cut outside its groups | at which marks a text parts | — | `parts(text, next, [(open, close)…])` → the parts | — |
| `flat` | a text on one line | that each run of white space is one space | — | `flat(text)` → it on one line | — |
| `shorten` | a text cut to whole lines | where a text that is too long ends, and how much is left | — | `shorten(text, bytes)` → the head, and how many lines are left | — |

The five names of the cases come from strum (`VariantNames`), so that a sixth is said once, where it is declared.

## 2. How the smaller make the larger

`Case` writes a name from its `words`, and its refusal lists the names strum gives it. `says` asks `is_letter` of the
characters around each place of the term. The rest stand alone.

## 3. The order

| Layer | Modules | Uses |
|---|---|---|
| 0 | `words`, `names`, `starts`, `parts`, `flat`, `shorten`, `line` | nothing |
| 1 | `case`, `says` | `words`; `names` |

No module uses one of its own layer or above it, so there is no circle.

## 4. Main flows

```
words(name):       for each character: close the word when it is no letter or digit, or a capital that begins
                   one (after no capital, or the last of a run before a small letter); keep it, small, when it is
                   a letter or digit. The closed words that are not empty, in order.
Case.write(name):  snake, kebab, upper: the words joined by `_`, `-`, `_` in capitals;
                   pascal: each word with a capital first; camel: so, but the first word as it is
Case.holds(name):  snake, kebab: only `_` or `-`, letters that are no capitals, digits; upper: only `_`, letters
                   that are not small, digits; camel, pascal: only letters and digits, the first letter small or a
                   capital
Case from text:    its name in small letters, else UnknownCase(text), told with the five
names(text):       from each character that may be in a name, after one that may not, to the next that may not
says(text, term):  some place of term in text with no character of a name right before or after it
starts(text, name, separator): name is not empty, and text is name or starts with name, then separator
parts(text, next, groups): text cut at each next where as many opens as closes of its groups are before it, all
                   of them counted as one
flat(text):        the words of text apart by white space, joined by one space
shorten(text, bytes): text, 0 when it fits; else the head up to the last end of a line within bytes, or to the
                   last character's end there, and the lines that are not empty after it
```

## 5. Where the cases differ

`Case` is five, each an arm of one `match` in `write` and in `holds`: snake, kebab and upper are a mark between
words and a kind of letter they allow; camel and pascal join words by a capital and judge only the first letter.
The five arms are kept as they are written, not folded into two kinds: nothing asks for a sixth.

## Decided

- `words` lowercases with Unicode's full mapping, and a character that is neither a letter nor a digit is in no word:
  `İ` is `i̇`, and `cafe\u0301` is cut at its accent.
- `holds` judges no letter after the first for camel and pascal: `HTTP` is Pascal, `parseHTTPResponse` camel.
- One name for what a name is made of: `is_letter` is a letter, a digit or `_`, though `_` and a digit are no
  letters; it is the word the callers already had.
- A style of names (a case and most words), asked by the rules `each` and `tree` alike, is not here: each rule
  tells it in its own words (`not named` and `not called`), and what is left in common is `holds` and `words`.
