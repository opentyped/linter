# Where reusable functionality belongs

- Remove the caller’s vocabulary. If the contract still needs a product rule, keep
  it in that domain. Code shared by two endpoints can still be domain code.
- Prefer the standard library, a maintained dependency or an existing owner.
  Keep a single helper beside its caller. Share it within the app at the narrowest
  module that owns all uses.
- Extract a package when independent callers need the same contract or several
  related operations form a useful library. Group by subject, never by data type
  or a catch-all name such as `utils`.
- Follow the repository’s layout. For example, `packages/httpio/` can parse headers,
  `apps/server/src/api/middleware/` can resolve a session, and the resource handler
  chooses the required scope. The generic package must compile without the app.
