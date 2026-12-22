---
name: rebuild/readings
description: "Hold each stranger's reading against what is true, and act on it."
output: marks
---

# Rebuild readings

Each reading of `rebuild/door` is right, a fault of the door (a note on the part), or a case to test (a test written). A round with no fault ends the loop.

**Leaves:** every reading marked, and every case to test names a test that exists and runs.

**Tools:**

- **queue** *(new)*: every reading of the strangers is put on it; take them one by one with `next`, and `mark` each as done
- `show`, `note`: the part as it is, and what is wrong with its door
- **write** *(new)*: write the tests, and nothing else

**Taken from:** architect `isolation` steps 6–7; skills `design/isolation`, `review/tests`.
