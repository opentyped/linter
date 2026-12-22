---
name: setup/domains
description: "Split what a large project is about into domains, each with a border, by how general each part is."
output: writes
---

# Domains

Find where the project is really several smaller ones, and give each a layer of its own with what it is for and what it may use, the most general first.

**Leaves:** `arch/arch.spec` with one layer per domain, each with `describe` and `uses`; `flow`, `uses` and `cycles` checked. What crosses a new border is what `check` finds, not the agent's list.

**Tools:**

- `overview`, `callers`, `callees`, `impact`: what uses what
- `check`, `place`, `lock`
- **write** *(new)*: write `arch/arch.spec`, and nothing else

**Taken from:** architect `domains`; skills `structure/domains`, `structure/layers`, `structure/levels`, `structure/services`.
