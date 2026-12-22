---
name: design/blind
description: "Design a package's concepts from its requirements alone, without looking at the code."
output: writes
---

# Design blind

Name the concepts the requirements need, as the field names them, who knows whom one way only, and nothing more than is asked. The code is not seen, so that what exists does not decide the design.

**Leaves:** `{subject}/concepts.md` with its parts; what needs what has no circle.

**Tools:**

- **packet** *(new)*: it is given `requirements.md`, and nothing of the code, and no other tool: it sees nothing else
- **scratchpad** *(new)*: a place of its own to write the concepts and their sketches as it works, before anything goes into the repository
- **write** *(new)*: write `{subject}/concepts.md`, and nothing else

**Taken from:** architect `blindesign`; skills `method/blindesign`, `design/concepts`, `design/naming`.
