# Concepts: what is downloaded

Designed from `requirements.md`; this says the code as it is. The crate is one namespace, `download`, its types
named at its root (`download::Cache`).

## 1. The concepts

### Primitive values

- **`Sha256`**: 32 bytes. *Alone:* hashing (`sha2`), and reading and writing 64 hex digits. *Asked:* `of(bytes)`,
  `parse` (`FromStr`; a text that is not 64 hex digits is refused, in either case), `Display` in lowercase hex,
  `Serialize` as that, `Deserialize` of lowercase hex only (what was serialized is read back as it was written).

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

## Decided

- Hashing is of the field, not of downloads: the generic architect may give it a package of its own afterwards.
- The directory and what is kept in it by SHA-256 are one `Cache`: every caller is given them together, and the
  index keeps its own files beside what is fetched.
