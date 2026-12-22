---
name: review/ports
description: "Mark what the code does that is not its subject: the network, the disk, other programs, the clock."
output: marks
---

# Review ports

Go through every source file of the subject on the queue. For each, look at each capability reached from outside, its verbs and its callers; what is mixed in with it. Note what is wrong on the very thing it is about, in two or three sentences: what, why it matters, how to fix it. Change nothing.

**Leaves:** every source file of the subject marked, `clean` or `noted`; a file is marked `noted` only if a note of this run is on it, and every note still holds; notes begin `port <capability>:`.

**Tools:**

- **queue** *(new)*: every source file of the subject is put on it; take them one by one with `next`, and `mark` each as done
- `outline`, `show`, `callers`, `callees`, `like`, `explore`: the code and what uses it
- `note`, `notes`: say what is wrong where it is

**Taken from:** architect `ports` steps 1, 2, 7, 9; skills `structure/ports`, `structure/generic`.
