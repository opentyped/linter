# Concepts: what is downloaded

Designed from `requirements.md`; this says the code as it is. The crate is one namespace, `download`, its types
named at its root (`download::Address`).

## 1. The concepts

### Primitive values

- **`Sha256`**: 32 bytes. *Alone:* hashing (`sha2`), and reading and writing 64 hex digits. *Asked:* `of(bytes)`,
  `parse` (`FromStr`; a text that is not 64 hex digits is refused, in either case), `Display` in lowercase hex,
  `Serialize` as that, `Deserialize` of lowercase hex only (what was serialized is read back as it was written).
- **`Address`**: an `https://` URL. *Alone:* the network (`ureq`). *Asked:* `parse` (anything else is refused),
  `fetch()` (a minute at most, 64 MiB at most), `load(sha256, cache)`: what the cache keeps as it, or fetched, kept,
  and refused when it is no longer that. `Display` as written.

### Entities

- **`Cache`**: the directory this program keeps what it fetches in, by SHA-256 (with `cacache`); others keep in it
  too (the index's `indexes/`). *Asked:* `locate()` (`XDG_CACHE_HOME` when set and absolute, else `$HOME/.cache`,
  then `opentyped/linter`; neither is an error), `directory()`, `has(sha256)`, `get(sha256)` (no network: missing or
  damaged is an error), `keep(bytes) -> Sha256`.

## 2. The order

| Layer | Namespace | Uses |
|---|---|---|
| 0 | `sha256` (Sha256) | `sha2`, `serde` |
| 1 | `cache` (Cache) | 0, `cacache`, environment |
| 2 | `address` (Address) | 0–1, `ureq`, network |

Every edge points down. `Cache` keeps and gives without the network; `Address::load` asks the cache first.

## 3. The main flows

```
address.load(sha256, cache):
  cache.get(sha256), else bytes ← address.fetch(); found ← cache.keep(bytes); found = sha256, or refused

the SHA-256 an address has now (arch's pin of a spec): cache.keep(address.fetch())
```

## Decided

- Hashing is of the field, not of downloads: the generic architect may give it a package of its own afterwards.
- The directory and what is kept in it by SHA-256 are one `Cache`: every caller is given them together, and the
  index keeps its own files beside what is fetched.
- `ureq` and `cacache` are used here and nowhere else: `arch/arch.spec` makes the crate a layer of parsing,
  `download`, and confines them to it.
