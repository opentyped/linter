# Assigning layers in arch.spec

- **entrypoint** — Choose implementations at startup. Translate requests in transport handlers.
- **domain** — Coordinate operations in use cases. Enforce product rules in domain objects.
  Cross domains through public interfaces.
- **external** and **std** — Keep reusable code free of imports from product domains.
- Check cycles separately between layers, packages, modules and types. Break a cycle by merging
  inseparable parts, extracting a shared concept or passing a dependency from the caller.
- Test path patterns against a hypothetical new sibling file.
