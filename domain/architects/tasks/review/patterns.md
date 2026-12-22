---
name: review/patterns
description: "Find code that has the problem a well-known pattern is for."
output: marks
---

# Review patterns

Go through every source file of the subject on the queue. For each, look at the signs looked for, and each problem with its pattern. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `patterns`; skills `design/patterns`, `design/concepts`.
