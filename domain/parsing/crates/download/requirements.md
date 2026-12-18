# Requirements: what is downloaded

It fetches a file from an `https://` address, and keeps it by its SHA-256, so that what was kept once is had again
without the network, and can be nothing else. The source of the code, the spec's lock, the architecture, the index
and every program ask it.

## What it is given

- An address, and the SHA-256 what it answers must have (`hash::Sha256`); or bytes.
- The environment: `XDG_CACHE_HOME` and `HOME`.
- The network, for what is not kept yet.

## What it gives back

1. **A place to keep**: the directory where what is fetched is kept, which others may keep in too; whether what has
   a SHA-256 is kept; what is kept as one; bytes kept, with their SHA-256.
2. **What an address answers**: now, fetched; or as a SHA-256 says it must, kept or fetched and kept.

## The rules it keeps

**The place to keep** is `opentyped/linter` in `XDG_CACHE_HOME`, when that is set and absolute, else in
`$HOME/.cache`. Neither is an error that names both. What is kept is kept by what it is, so the same content is kept
once. What is not kept, or is kept damaged, is an error, and never fetched by the place itself. A malformed SHA-256
is not kept.

**An address** starts with `https://`, or is refused. Fetching it is the one thing that asks the network, and takes
a minute at most, and 64 MiB at most. Asked as a SHA-256, what is kept under that is given without the network;
what is not kept, or is kept damaged, is fetched again; if it is no longer that, it is refused, and not kept:
`<address> changed: expected sha256 <a>, found <b>`; else it is kept.

## What is not required

- Any address but `https://`: nobody names one.
- Any hash but SHA-256: nobody names one.
- Removing what was kept: nobody asks for it.
