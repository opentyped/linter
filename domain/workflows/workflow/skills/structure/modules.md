# Enforcing package boundaries by language

- **Rust** — Keep exports in `lib.rs` and startup in `main.rs`. Use `pub(crate)` for internal
  cross-module access. Check workspace versions with `inherit` and dependencies with `unused`.
- **Python** — Locate package boundaries via `pyproject.toml`. Keep startup out of `__init__.py`.
  Check import cycles between files.
- **TypeScript** — Restrict package and folder dependencies with `uses`. Confine `fetch` to the API
  layer. Check re-exports with `opens`.
