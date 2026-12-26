# Configuring and verifying arch.spec rules

- During setup use `workflow_apply` for the approved spec. List rules with `arch_rules()`,
  inspect settings with `arch_rules(names=["owned","uses"])` and read `linter describe arch.spec` for syntax.
- Justify the `untracked` limit and each exclusion. Mark tests with `tests`.
- Check file ownership with `owned`, paths with `tree`, required contents with `files` and imports
  with `resolved`.
- Restrict dependencies with `flow` and `uses`. Restrict external access with `confine`.
  Check `cycles` across domain instances, modules and files.
- Check entities with `cohesive`, `empty` and `each`. Example limits are 12 methods per type and
  four parameters per public function. Check decomposition with `whole`, `cycles` and `slim`.
- After authorized manual spec edits, run `linter fmt` then `linter lock` to update `arch/arch.db`.
  Inspect layers with `arch_overview()`, uncovered files with `linter gaps` and proposed paths
  with `arch_overview(path="src/pay.ts")`.
- Run `arch_check`. Report skipped files, exceptions, tool errors and violations separately.
  Never weaken rules to pass. Only the user can accept violations.
