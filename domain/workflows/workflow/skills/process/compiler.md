# Extend compiler checks across project boundaries

- Follow a contract from its definition to the last caller. Find where a typed
  value becomes a string, untyped JSON or a manually copied interface.
- Generate each consumer’s types and operations from the authoritative definition.
  Use them at the call site. A cast to a locally declared shape hides incompatibilities.
- Build in dependency order. For example, derive OpenAPI from Rust request and
  response types, regenerate the TypeScript client, then run `tsc` on the UI.
  A renamed Rust response field should fail at every UI access using the old name.
- Prove the check with a temporary breaking change. If the consumer still builds,
  look for stale generated files, unchecked casts or callers excluded from the build.
- Validate untrusted data at runtime. Generated types cannot verify what a deployed
  server actually sends.
