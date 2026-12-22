---
name: review/slop
description: "Find where a solution was picked badly: code that runs and is not simple."
output: marks
---

# Review slop

Go through every source file of the subject on the queue. For each, look at each piece of work: its problem, the simplest concept that solves it, and how far the code is from it. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `slop`; skills `review/slop`, `design/concepts`.
