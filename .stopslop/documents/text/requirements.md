---
template: requirements
directory: packages/text
dependencies:
  directories:
  - packages/text
reviewed:
  packages/text: 5ed21cd6c40300d4
---
# Identifiers, groups and text limits

## What it is given

Unicode text, case names, terms, prefixes, separators, grouping pairs or byte budgets.

## What it gives back

Words, names, matches, fields, flattened text or a prefix and omitted line count.

## Rules

- Split on non-alphanumerics and before capitals following noncapitals or preceding lowercase letters. Lowercase nonempty words using Unicode rules. `HTTPServer2fa` yields `http`, `server2fa`.
- `Case::write` formats `two words` as `two_words` (`snake`), `two-words` (`kebab`), `TWO_WORDS` (`upper`), `TwoWords` (`pascal`) or `twoWords` (`camel`). `UnknownCase` reports the rejected spelling and all choices.
- `Case::holds` allows only alphanumerics and the style’s separator. Snake and kebab forbid uppercase. Upper forbids lowercase. The first letter, if any, must be lowercase for camel and uppercase for Pascal. `HTTP` passes Pascal but becomes `Http`. A single letter may expand into several characters. Pascal turns `ßeta_1h` into `SSeta1h`.
- Identifiers are maximal runs of alphanumerics and `_`, indexed by starting byte offset. In `é9!next`, `next` starts at byte 4. `says` matches terms with no adjacent identifier characters.
- `starts` requires a nonempty prefix followed by the separator or end of text.
- `parts` splits only where combined group depth is zero before the separator. Preserve whitespace and empty fields.
- `flat` trims and collapses Unicode whitespace to single spaces. `same_ignoring_whitespace` ignores only whitespace, even within words.
- `shorten` keeps fitting text. Otherwise cut before the last fitting LF, keeping a preceding CR. Without one, keep the longest fitting UTF-8 prefix. Count nonempty omitted lines, including partial remainders.

## No requirements

Callers handle naming policy, grammar, acronyms, case-insensitive matching and path resolution.