# Concepts: digests of bytes

`hash` is what the standard library would have beside `std::hash`, and has not: a digest of bytes kept as a value.
Its subject is that digest: made from bytes, written in hex, read back. Its boundary is Go's `crypto/sha256` with
`encoding/hex`: it takes bytes and text, and knows nothing of where the bytes come from, of the network, of a cache,
of a lock or of what they mean. Fetching what a digest names is `download`'s; keeping it, the caller's.

## The concepts

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| `Sha256` | the SHA-256 of some bytes | what bytes are, whoever has them; how it is written | 32 bytes | `of(bytes)`; `of_parts(parts)`, each part's length before it; `check(bytes)`, else a `Mismatch`; read from text (`FromStr`), written (`Display`), serialized as that; made from and turned into its 32 bytes (`From`) | `sha2`, `hex`, `serde` |
| `Malformed` | a text that is no SHA-256 | how its refusal is told | the text, and why `hex` refused it | shown as `` `<text>` is no SHA-256 ``, the cause below | — |
| `Mismatch` | bytes that are not the SHA-256 they must be | how that is told | what was expected, and what they are, in hex | shown as `expected sha256 <a>, found <b>` | — |

The digest is `sha2`'s and the hex `hex`'s: neither is written here.

## What it would hold next

Each would fit under it without changing what is there: a digest fed in pieces as they come (Go's `hash.Hash`); a
SHA-512, and a SHA-1 as git names its objects; a digest written in base64, as a subresource's integrity is; an HMAC
of a message under a key; a digest of a file read as it streams.

## Decided

- Two readings, one strict. `Deserialize` reads lower-case digits only: it reads back what a tool serialized, a lock
  or a catalog, which this program wrote in lower case, so one written otherwise was not written by it and is
  refused. `FromStr` reads either case: what a person writes (a language's definition, whose digests `lang` reads
  through it) or another tool gives (`cacache`'s hex) is a digest whatever the case of its letters. Both refuse
  what is not 64 hex digits.
- A SHA-256 is its 32 bytes, not its text: two texts of one digest, in two cases, are one value.
