---
name: setup/layout
description: "Write the layers the person chose into `arch.spec`, held by rules, so that the next feature edits no line."
output: writes
---

# Layout

Write the chosen layers, what each may use, and the rules that hold them, the strictest that hold today. Never loosen a rule, let anything off or accept a finding to make the check pass.

**Leaves:** `arch/arch.spec`, locked: `owned`, `flow`, `uses` and `tree` checked (`resolved` where the language has packages), `gaps` empty, and no `except`, let-off or accepted finding added. What `check` still finds is reported, not hidden.

**Tools:**

- `place`, `gaps`, `check`, `describe`, `catalog`, `add`, `lock`, `fmt`: the spec and its rules
- **write** *(new)*: write `arch/arch.spec`, and nothing else

**Taken from:** architect `layout` steps 4–7; skills `structure/layers`, `structure/levels`, `structure/documentation`.
