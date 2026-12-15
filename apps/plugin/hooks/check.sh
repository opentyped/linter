#!/bin/sh
# Before an agent says it is done: what it left against arch.spec is told to it, once. Nobody asked
# for this, so no program the repository names is run: `check` itself does that.
input=$(cat)
case "$input" in *'"stop_hook_active":true'* | *'"stop_hook_active": true'*) exit 0 ;; esac
hooks=$(cd "$(dirname "$0")" && pwd)
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
. "$hooks/spec.sh"
has_spec || exit 0
found=$("$hooks/../bin/linter" check --no-run 2>&1)
case $? in
  0) exit 0 ;;
  1) echo "arch.spec is not kept. Fix the code, not the spec:" >&2 ;;
  2) echo "Whether arch.spec is kept could not be checked:" >&2 ;;
  # The program is not there, or does not start: that is for the person, and nothing the agent did.
  *) printf '%s\n' "$found" >&2; exit 1 ;;
esac
printf '%s\n' "$found" | head -60 >&2
lines=$(printf '%s\n' "$found" | wc -l)
[ "$lines" -le 60 ] || echo "… and $((lines - 60)) lines more: \`linter check\` has them all." >&2
exit 2
