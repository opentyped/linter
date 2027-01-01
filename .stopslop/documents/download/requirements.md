---
template: requirements
directory: domain/parsing/crates/download
dependencies:
  directories:
  - domain/parsing/crates/download
reviewed:
  domain/parsing/crates/download: 1ca16dbb15185f83
---
# Download and cache guarantees

## What it is given

An address beginning with `https://` for a fetch, a SHA-256 for a cache lookup, both for a pinned load, or bytes to store.

## What it gives back

The cache directory, entry presence, stored bytes or their digest. An address can return its current response or the bytes matching a pin.

## Rules

- Choose an absolute `XDG_CACHE_HOME` or fall back to `$HOME/.cache`. If neither is available, name both variables in the error. Call `Cache::under` to supply a base directory directly. Prefer `opentyped/stopslop` under that base. If absent, reuse an existing `opentyped/linter` directory in place for reads and writes. Propagate errors checking the new path.
- Store identical bytes once. Reject malformed digests. Direct cache reads never fetch. Missing or damaged entries are errors.
- For a pinned load, return a valid hit without fetching. After a cache read failure, fetch from the address. Reject a mismatch before storage and identify the address and both digests. Propagate write failures.
- Limit each fetch to one minute and 64 MiB. Distinguish access denial, missing resources, timeouts, rate or size limits and other network failures. Keep driver details and private URLs out of user-facing network errors.

## No requirements

Other address schemes, other digest algorithms and cache eviction are outside scope.
