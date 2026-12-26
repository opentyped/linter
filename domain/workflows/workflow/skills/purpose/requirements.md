# Separating requirements from current behavior

- For each observed behavior, identify the user request, public guarantee or caller that depends
  on it. A passing test alone can preserve an accidental behavior.
- Write paired cases that demand different answers. A lookup with no match returns absence.
  Two equally plausible matches require an ambiguity result.
- Record exclusions and unresolved tradeoffs in the user's vocabulary.
