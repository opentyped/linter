# Evidence for a review finding

- Count examined, skipped and uncertain items separately.
- Find candidates with `code_search(query="payment retry")` or `code_outline(targets=["src"])`.
  Copy a `files[].items[].target` into `code_expand(targets=["src/pay.ts:42"])` for source
  and dependencies or `code_impact(targets=["src/pay.ts:42"])` for consumers and tests.
  Verify `possible` matches. Read any `notice` and continue with `offset` set to `next` if present.
- Confirm ranked matches and manifest dependencies at call sites or resolved references.
  Check index freshness and coverage before claiming a use is absent.
- Record location, trigger, consequence and fix. Separate reproduced failures from risks.
  Merge findings only when both cause and fix match.
