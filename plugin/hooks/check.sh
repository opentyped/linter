#!/bin/sh
# Before an agent says it is done: what it left against arch.spec is told to it, once.
input=$(cat)
case "$input" in *'"stop_hook_active":true'* | *'"stop_hook_active": true'*) exit 0 ;; esac
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
[ -f arch.spec ] || exit 0
found=$("$(dirname "$0")/../bin/linter" check 2>&1)
case $? in
  0) exit 0 ;;
  1) echo "arch.spec is not kept. Fix the code, not the spec:" >&2 ;;
  2) echo "Whether arch.spec is kept could not be checked:" >&2 ;;
  # The program is not there: that is for the person, and nothing the agent did.
  *) echo "$found" >&2; exit 1 ;;
esac
echo "$found" | head -60 >&2
exit 2
