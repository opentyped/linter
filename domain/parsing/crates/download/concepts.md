# Concepts: what is downloaded

Designed from `requirements.md`; this says the code as it is. The crate is one namespace, `download`, its types
named at its root (`download::Sha256`).

## 1. The concepts

### Primitive values

- **`Sha256`**: 32 bytes. *Alone:* hashing (`sha2`), and reading and writing 64 hex digits. *Asked:* `of(bytes)`,
  `parse` (`FromStr`; a text that is not 64 hex digits is refused, in either case), `Display` in lowercase hex,
  `Serialize` as that, `Deserialize` of lowercase hex only (what was serialized is read back as it was written).

## 2. The order

| Layer | Namespace | Uses |
|---|---|---|
| 0 | `sha256` (Sha256) | `sha2`, `serde` |

## Decided

- Hashing is of the field, not of downloads: the generic architect may give it a package of its own afterwards.
