---
template: use-case
directory: '.'
---
# Which result changes the exit status?

## What

A developer wants to know whether a reported violation still requires action.

## How

The rule report combines completed check results with host diagnostics and separates exceptions and skipped rules. For an ordinary finding, try the first valid directive matching the declared rule and location before any spec glob. An exception pattern matches a finding path. A malformed directive excuses nothing. Firm findings and host diagnostics stay open.

## Why

check PATH filters the project report by location. Exit 1 means an open finding survived. Exceptions and skipped rules alone give 0. A dependency violation alone also gives 0. Errors exit 2.