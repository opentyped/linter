# Turn recurring decisions into enforceable project conventions

- Before adding another instance, inspect sibling code and the rules that cover it.
  Reuse the established convention. If siblings disagree, propose one choice and
  identify what must migrate.
- Define the scope, the allowed forms and the reason for each exception. Give one
  valid example and one plausible mistake. A new sibling must inherit the rule
  without a new entry in the spec.
- Prefer compiler checks. Encode remaining structural constraints in `arch.spec`.
  If no rule can express a convention, report the gap and propose a rule. Apply
  policy changes only within the authorized scope.
- Prove enforcement on a temporary fixture. The valid example must pass and the
  mistake must fail under the intended rule. A passing check on unrelated files
  proves nothing about coverage.
