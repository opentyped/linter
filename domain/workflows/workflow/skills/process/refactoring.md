# Detecting regressions during refactoring

- Capture real outputs, edge cases and failures before editing. Compare with a trusted reference
  when available.
- Change one concept per step, simplest first. Rebuild and replay identical inputs after each step.
  Explain every difference. Submit behavior fixes separately.
- Remove the old path after verification. If both versions must coexist, specify a rollback
  procedure and when compatibility ends.
