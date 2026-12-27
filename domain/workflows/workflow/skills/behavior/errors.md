# Classify failures by what the caller can do

- Define one error vocabulary per project. Start with gRPC status kinds and keep
  distinctions that change recovery. Invalid input needs correction, a failed
  precondition needs a state change, and an unavailable dependency may recover.
- Every failure crossing a domain or external adapter boundary must have a known
  kind. Classify local errors where their meaning is known. A generic library can
  keep its own errors. Translate them when the application consumes them.
- Give callers a stable reason when the kind alone is ambiguous. Include a safe
  message and relevant fields. Preserve the original cause internally when adding
  context. Never expose driver diagnostics or branch on message text.
- In Rust, implement `Classify` for domain errors with safe display text. For a
  driver failure use `Error::unavailable("store busy").caused_by(driver)`.
  Serialize only `kind`, `message`, optional string `reason` and `details`.
  Put validation errors in `details.fields` and recovery values in `details.metadata`.
- Map kinds once per transport. A duplicate key and a lost concurrent update can
  both map to HTTP 409. Keep `AlreadyExists` and `Aborted` distinct so callers can
  choose another key or restart the transaction. Document the mapping in the API.
- A successful search can return zero matches. A failed search must report failure.
  During resolution, continue after a local miss, report ambiguous candidates,
  mark external references and explain why an unknown result stopped resolution.
