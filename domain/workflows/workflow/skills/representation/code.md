# When to introduce a type or function

- Give incompatible units distinct types when the compiler would otherwise accept either.
  For example, use `ByteOffset` and `CharOffset` instead of two `usize` parameters.
- In Rust, move fields valid in only one case into that enum variant.
- If every caller passes a literal mode flag, name the operations separately.
- Extract a function for reuse, construction, isolated testing or optimization. Inline trivial forwarding.
- Let `from_config_path` read the file and delegate validation to `from_config`.
  Callers with parsed settings can skip I/O.
- Put sorting, filtering and paging on the collection.
- Pass cancellation and tracing together in the request context.
