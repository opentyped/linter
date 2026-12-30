---
template: requirements
directory: domain/linting/crates/setting
dependencies:
  directories:
    - domain/linting/crates/setting
reviewed:
  domain/linting/crates/setting: 344c29b2da9eb065
---
# Reading a spec directive

## What it is given

A parsed directive has a name, ordered arguments, uniquely keyed properties and ordered child directives. Values may be text, signed 64-bit integers, finite 64-bit floats or booleans. A separately compiled rule receives the same directive as JSON.

## What it gives back

The reader can obtain the name, arguments, typed properties and children, then check for unused input. A refusal names the offending directive and explains the fault. Values in diagnostics use spec notation, including quoted text and `#true` or `#false`.

## Rules

- Return raw arguments in order. Any request marks the whole list as read, even on failure. A text request rejects the first nontext value. A request for exactly one text checks type before count. `returns 3 4` reports the unexpected `3`. With only text, any count except one fails.
- A present property counts as read even if conversion fails. Report its key and the conversion error. Asking for an absent property marks nothing. An omitted `max` gives `None` for an optional limit. A required limit reports the missing `max=` without a conversion error.
- Stop at the first unused input. Check arguments first, then properties in key order, then children. Report the first offending value, key or unopened child’s name. For an opened block, check every child recursively in written order. In `outer { inner "x" }`, opening the block still leaves `"x"` unread on `inner`.
- A JSON round trip preserves values, order and nesting. Every part starts unread on receipt, even if the sender already read it.

## No requirements

The reader supplies no defaults or list of permitted keys. The spec handles line numbers, formatting, duplicate keys, nulls, out-of-range numbers and which clauses reach a rule. Transport needs no second spec validation. Reading a directive requires no external state.
