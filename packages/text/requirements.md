# Requirements: text

What Rust's `str` and Go's `strings` would have, and have not, for text as code writes it: the words of a name, how
a name is written, the names in a text, a term said by itself, a name inside another, a text cut outside its
groups, a text on one line, and a text shortened to whole lines. The rules that judge names ask it, and so do
reading imports, linking code, search, and an answer too long for an agent.

## What it is given

Text, and nothing else: no disk, no clock, no setting. The same question has the same answer.

- **Names** as code and files write them, in any script: `walletIndex`, `HTTPServer`, `market_candle_1h`, `__init__`.
- **The name of a case**, as a spec writes it: `snake`, `kebab`, `camel`, `pascal`, `upper`.
- **A text and a term** looked for in it: a line of code, `git`, `.json`.
- **A qualified name**, a name, and the separator of their language: `serde::de`, `serde`, `::`.
- **A text with groups**: `a::{b, c as d}`, with the mark that parts it and the pairs of marks that open and close
  its groups: `,`, and `<` with `>`, `(` with `)`.
- **A text and a number of bytes** it is to fit in: an answer, and 40,000.

## What it gives back

- The words of a name, in small letters, in order.
- A name written in a case; whether a name is in a case; the case a spec names, or why it names none.
- Whether a character may be in a name; the names written in a text, each with where it starts.
- Whether a text says a term by itself.
- Whether a qualified name is a name or something in it.
- The parts of a text between its marks outside every group.
- A text on one line.
- The longest head of a text in whole lines within a number of bytes, and how many lines are left after it.

## Rules

**Words.** A name is cut into words, each in small letters: at each character that is no letter or digit, which is
in no word (`wallet_index` is `wallet`, `index`; `__init__` is `init`); before a capital that follows no capital
(`walletIndex`); and a run of capitals is one word, but its last capital begins the next when a small letter follows
it (`HTTPServer` is `http`, `server`). Digits stay with what is before them: `User2fa` is one word, `market_candle_1h`
is `market`, `candle`, `1h`. A name with no letter or digit has no words.

**Cases.** There are five, named exactly so; any other name is refused with the five listed. A name is in a case
when: snake, it has only small letters, digits and `_`; kebab, only small letters, digits and `-`; upper, only
capitals, digits and `_`; camel, only letters and digits, its first letter small; pascal, only letters and digits,
its first letter a capital, so that one word in capitals (`HTTP`) is Pascal. A name written in a case is its words
joined: snake by `_`, kebab by `-`, upper by `_` in capitals, Pascal each word with a capital first, camel alike but
its first word all small.

**Names in a text.** A character may be in a name when it is a letter, a digit or `_`. The names in a text are its
longest runs of such characters: `a.b(c_1)` has `a`, `b`, `c_1`.

**A term in a text.** A text says a term where the term is in it, and the character right before and right after it,
if any, may be in no name: `git` is said in `run git add`, not in `digit` nor in `my_git`; `.json` in `a .json file`,
not in `package.json`. Capitals count.

**Groups.** A text is cut at each mark that parts, where it is outside every group: `a.{b, c}, d` at `,` with `{`
and `}` is `a.{b, c}` and ` d`. What a group holds is what is before its close, cut so at the close itself. Groups of
several pairs are counted as one depth, whatever pair opens or closes: `K, Map<(A, B)>, V` at `,` is three parts.

**One line.** A text on one line is its words apart by white space, the ends of lines too, joined by one space, with
none before or after them: `fn a(\n    b: u8,\n)` is `fn a( b: u8, )`.

**Shortening.** A text within its bytes is all of it, with no line left. One longer is cut at the end of its last
line within them, the end of the line not kept, and the lines left after it that are not empty are counted:
`ab\ncd\n\nef` within 6 is `ab\ncd`, and 1 left. When the first line alone is longer, it is cut where the last
character within them ends, so that no character is cut in two (as Python's `textwrap.shorten` cuts at words).

**A name in another.** A text is a name, or something in it, when it is that name, or starts with it and the
separator: `serde::de` is in `serde` by `::`, `serde_json` is not. Nothing is in the empty name.

## No requirements

No list of acronyms: `HTTP` is one word because of its capitals alone. No match regardless of capitals. No paths:
those are relative-path's. No patterns of the spec: those are sdk's.
