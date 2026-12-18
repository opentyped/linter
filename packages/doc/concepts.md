# Concepts: what a file of code says of itself

## 1. The concepts

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| about | what a file says of itself | which lines of a file are its own words | — | `about(source)` → the text, its `//!` taken off; empty when there is none | — |

It is a package of its own, beside the standard library, as it knows nothing of a spec or a rule: `sdk::rule!`
gives it as a rule's `about`, and the spec's glossary reads its own text with it.

## 2. How the smaller make the larger

`about` is one function, of a text to a text.

## 3. The order

One layer, one module: `about`, which uses nothing.

## 4. Main flows

```
about(source):
  for each line of source, from the first, while it begins //!:
     take off //!, then one space if one follows
  those lines, joined by line breaks         -- empty when there is none
```

## 5. Where the cases differ

There are none: a line begins with `//!`, or it ends what the file says.

## Decided

- An `about` line begins with `//!` at its very first character. A line ends at `\n`, and a `\r` before that is part
  of the break. Only one space after `//!` is taken off; a tab after it is kept. `//!` alone is an empty line of it.
