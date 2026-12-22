---
name: setup/scope
description: "Make the linter read only what this project wrote: nothing installed, built or generated."
output: writes
---

# Scope

Find what in the repository was not written by its people (dependencies, build output, generated and copied code) and say so in `arch.spec`, so that nothing after this reads it. Ask Git first what it ignores.

**Leaves:** `.gitignore` and `arch/arch.spec` with `ignore … reason=`, `tests` and `untracked max=`. Done when the spec and its lock exist, `untracked` is checked, `init` no longer refuses, and no code file changed.

**Tools:**

- `files`, `gaps`, `status`: what is there, and what the spec says nothing of
- `init`, `lock`: begin the spec and accept it
- **write** *(new)*: write `.gitignore` and `arch/arch.spec`, and nothing else

**Taken from:** architect `scope` (all); skill `structure/scope`.
