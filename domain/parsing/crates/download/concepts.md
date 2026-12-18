# Concepts: what is downloaded

Designed from `requirements.md`; this says the code as it is. The crate is one namespace, `download`, its types
named at its root (`download::Address`).

## 1. The concepts

### Primitive values

- **`Address`**: an `https://` URL. *Alone:* the network (`ureq`). *Asked:* `parse` (anything else is refused),
  `fetch()` (a minute at most, 64 MiB at most), `load(sha256, cache)`: what the cache keeps as it, or fetched, refused
  when it is no longer that, and only then kept. `Display` as written.

### Entities

- **`Cache`**: the directory this program keeps what it fetches in, by SHA-256 (with `cacache`); others keep in it
  too (the index's `indexes/`). *Asked:* `locate()` (`XDG_CACHE_HOME` when set and absolute, else `$HOME/.cache`,
  then `opentyped/linter`; neither is an error), `directory()`, `has(sha256)`, `get(sha256)` (no network: missing or
  damaged is an error), `keep(bytes) -> Sha256`.

## 2. The order

| Layer | Namespace | Uses |
|---|---|---|
| 0 | `cache` (Cache) | `hash::Sha256`, `cacache`, environment |
| 1 | `address` (Address) | 0, `hash::Sha256`, `ureq`, network |

Every edge points down. `Cache` keeps and gives without the network; `Address::load` asks the cache first.

## 3. The main flows

```
address.load(sha256, cache):
  cache.get(sha256), else bytes ← address.fetch(); sha256.check(bytes), or refused; cache.keep(bytes)

the SHA-256 an address has now (arch's pin of a spec): cache.keep(address.fetch())
```

## Decided

- Hashing is of the field, not of downloads: a SHA-256 is `hash::Sha256`, of the package `hash`, and nothing of it
  is here.
- The directory and what is kept in it by SHA-256 are one `Cache`: every caller is given them together, and the
  index keeps its own files beside what is fetched.
- `ureq` and `cacache` are used here and nowhere else: `arch/arch.spec` makes the crate a layer of parsing,
  `download`, and confines them to it.
