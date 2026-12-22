---
name: review/dependencies
description: "Judge every edge out of a module: it flows one way, from main to std, with no circle."
output: marks
---

# Review dependencies

Go through every source file of the subject on the queue. For each, look at each edge out of the module judged. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds; each circle `cycles` finds in the subject has a note.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `dependencies` steps 1–4, 7; skills `structure/dependencies`, `structure/levels`, `structure/layers`.
