# Requirements: hash

What Rust's `std::hash` and Go's `crypto/sha256` with `encoding/hex` would give together, and Rust's standard library
has not: the digest of some bytes, kept as a value, written as text and read back. `std::hash` hashes the keys of a
map, and its hashes are not the same from one program to the next; a digest is. What is fetched and kept by what it
is asks it, and so do a lock, a catalog, a definition's modules, the index's fingerprint and the store's embeddings.

## What it is given

Bytes, whole or in parts; a digest written as text, or kept as its 32 bytes; or bytes and the digest they must have.

## What it gives back

1. **A SHA-256** of any bytes, or of parts of them told apart.
2. **Its text**: 64 hex digits, in lower case; and a SHA-256 read from them, or why they are none. Its 32 bytes, and
   a SHA-256 from them.
3. **A check**: whether bytes are the SHA-256 they must be, or what they are instead.

## Rules

**A SHA-256** is that of FIPS 180-4, 32 bytes. The same bytes have the same one, in any program and on any machine.
Of parts, it is that of each part in its order, its length before it in 8 bytes, the most significant first, so
that parts which run together into the same bytes (`ab`, `c` and `a`, `bc`) have two, and an empty part is one.

**Its text** is 64 hex digits, written in lower case, as `sha256sum` writes them. Text is read in either case; any
other text is refused, naming it: `` `<text>` is no SHA-256 ``. Serialized, it is its digits as written, and only
those are read back: what a program wrote, it reads as it was written.

**A check** passes when the bytes' SHA-256 is the one given, and is refused otherwise with both:
`expected sha256 <a>, found <b>`. Who checks says of what.

## No requirements

- Any digest but SHA-256: nobody names one.
- A digest fed in pieces, as they come: every caller has its bytes whole.
- The hashes of a map's keys: those are `std::hash`'s.
