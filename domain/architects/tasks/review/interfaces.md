---
name: review/interfaces
description: "Find what things across the codebase have in common, to fit one small interface."
output: marks
---

# Review interfaces

Go through every source file of the subject on the queue. For each, look at each entity's kin found across the codebase. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds; the note is on the first entity of a group.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `interfaces`; skills `design/interfaces`, `design/concepts`, `design/naming`.
