---
name: review/lean
description: "Mark what is hard to understand, and the features that are nice to have but not needed."
output: marks
---

# Review lean

Go through every source file of the subject on the queue. For each, look at how hard the file is; each feature followed to a need. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `lean`; skills `review/lean`, `design/functions`.
