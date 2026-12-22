---
name: review/paths
description: "Hold each file against what its path promised, and mark it."
output: marks
---

# Review paths

Go through every source file of the subject on the queue. For each, look at its guess (`guess/paths`); what it holds; whether the path misleads, says too little, or is a bucket. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds; every directory of one file has a note, and every path proposed passes `place`.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architects `glance` steps 2, 4, 7–8 and `paths` steps 3–5; skills `review/glance`, `design/naming`.
