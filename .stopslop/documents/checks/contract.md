---
template: use-case
directory: '.'
---
# Which code is allowed to run?

## What

Declare a named rule module in the specification. Configure each check that uses it. Register the Rust callback with sdk::rule!(check).

## How

Module loading precedes the program trust decision and can fail first. Without program trust, the rule host skips the entire rule if it declares any run permission, even when it would launch nothing. With trust, the command must still match a whole-word prefix. A check with no files skips only that configured use.

## Why

The guest can read the project. Authorized programs run on the host. The rule author must verify declaration coverage before counting.