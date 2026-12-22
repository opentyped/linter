---
name: review/tests
description: "Weigh each test by what it proves from the outside."
output: marks
---

# Review tests

Go through every test file of the subject on the queue. For each, look at each test classed: end to end, unit, or against a real driver; what it proves; what it touches of the world. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every test file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds; every test function has a note beginning `tests:`.

**Tools:**

- **queue** *(new)*: every test file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `tests` steps 2, 3, 5–7; skills `review/tests`, `structure/ports`.
