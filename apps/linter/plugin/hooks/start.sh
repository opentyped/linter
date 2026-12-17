#!/bin/sh
# What an agent should know of the repository before it is asked for anything.
. "$(dirname "$0")/spec.sh"
if has_spec; then
  echo "This repository is held to its arch.spec by \`linter\`. Before you add or move a file, ask its"
  echo "\`place\` tool what that may use, and \`check\` what you changed before you are done. Fix the"
  echo "code, not the spec. To know the code, ask \`explore\` first: it answers a question with the code,"
  echo "how it hangs together and what uses it. The skill arch:architecture has the rest."
elif git rev-parse --is-inside-work-tree > /dev/null 2>&1; then
  echo "This repository has no arch.spec. If the person wants its architecture, layers or conventions"
  echo "written down and held to, \`linter\` does that: the skill arch:architecture says how to set it up."
fi
