# What a project wrote

- A dependency is never read: `node_modules`, `vendor`, `.venv`, `target`. The linter refuses those it can
  prove were installed or built, by the marks their own tools leave there. It does not guess by name.
- Ask Git first: `git check-ignore <path>` and `git log --oneline -- <path>`. A directory with one commit
  that added thousands of files was copied in.
- Generated and committed is still not written here: it says so at its top, or a build makes it again.
- A copy of somebody's library that was changed here is the project's own by now. Ask.
- `ignore` takes a reason because the next person has to know whether it still holds.
