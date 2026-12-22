---
name: review/exposure
description: "Mark the private functions, and name those that are parts hidden."
output: marks
---

# Review exposure

Go through every source file of the subject on the queue. For each, look at each private function classed: a step that may stay private, or a part with its interface. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds; every private function of a marked file has a note beginning `exposure:`.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `exposure`; skills `review/exposure`, `design/isolation`, `design/interfaces`.
