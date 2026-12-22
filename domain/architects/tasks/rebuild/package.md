---
name: rebuild/package
description: "Rebuild a package as its design says, with the same answers before and after."
output: writes
---

# Rebuild package

Build the new code beside the old, one entity at a time, explaining every difference; the old goes in the same change. Before the first change the old answers on real projects are saved; after each step they are the same, or each difference is named.

**Leaves:** the package's code, in a worktree of its own. Done when build, tests and `check` pass after each step and the answers are the same, or each difference is named in its commit.

**Tools:**

- `show`, `callers`, `impact`, `affected`, `check`: what a change reaches
- **write** *(new)*: write the files of the package, and nothing else

**Taken from:** skill `method/refactor`; architect `entities` step 7.
