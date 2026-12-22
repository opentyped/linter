---
name: review/names
description: "Hold each name against what it promised, and mark it."
output: marks
---

# Review names

Go through every source file of the subject on the queue. For each, look at its guess (`guess/names`) against what `show` says; two names for one thing, one name for two. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architects `names` and `glance` step 5; skills `design/entities`, `design/naming`.
