---
name: setup/types
description: "Have the spec say how any type has to be, and never which types there are."
output: writes
---

# Types

From the entities named (`design/entities`), write the rules that hold every type: one thing each, never empty, at most so many methods. The spec lists no type the code declares.

**Leaves:** `arch/arch.spec` with `cohesive`, `empty`, `each` and `flow` checked, and naming no type of the code.

**Tools:**

- `check`, `describe`, `lock`
- **write** *(new)*: write `arch/arch.spec`, and nothing else

**Taken from:** architect `entities` steps 5–6 (the spec lines); skills `structure/layers`, `structure/levels`.
