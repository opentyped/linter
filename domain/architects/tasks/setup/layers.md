---
name: setup/layers
description: "Propose the layers, the most general first, and let the person choose which way things depend."
output: presents
---

# Layers

Read the folders and what uses what, and propose the layers: each a path pattern, what it is for, how general it is, and what it may use. Nothing is written: the person chooses.

**Leaves:** A table: pattern, what it is for, level, what it may use, and what breaks today. Each pattern matches files, and together they leave no top folder out.

**Tools:**

- `overview`, `files`, `callers`, `callees`, `impact`: the folders and what uses what
- `place`: what a path would be held to
- **present** *(new)*: hand in the result in its form; it is refused while a part is missing

**Taken from:** architect `layout` step 3; skills `structure/layers`, `structure/levels`, the languages of the repository.
