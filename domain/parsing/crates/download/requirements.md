# Requirements: what is downloaded

It keeps what is fetched from the network by its SHA-256, so that what was kept once is had again without the
network, and can be nothing else. The source of the code, the spec's lock, the architecture, the index and every
program ask it.

## What it is given

- Bytes, or a SHA-256 written as hex.
- The environment: `XDG_CACHE_HOME` and `HOME`.

## What it gives back

1. **A SHA-256**: that of any bytes; read from 64 hex digits; written as them, in lower case.
2. **A place to keep**: the directory where what is fetched is kept, which others may keep in too; whether what has
   a SHA-256 is kept; what is kept as one; bytes kept, with their SHA-256.

## The rules it keeps

**A SHA-256** is 64 hex digits, or refused. It is read in either case, and written in lower case, as `sha256sum`
writes it. Serialized, it is its digits as written, and only those are read back.

**The place to keep** is `opentyped/linter` in `XDG_CACHE_HOME`, when that is set and absolute, else in
`$HOME/.cache`. Neither is an error that names both. What is kept is kept by what it is, so the same content is kept
once. What is not kept, or is kept damaged, is an error, and never fetched by the place itself. A malformed SHA-256
is not kept.

## What is not required

- Any hash but SHA-256: nobody names one.
- Removing what was kept: nobody asks for it.
