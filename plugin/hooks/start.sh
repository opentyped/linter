#!/bin/sh
# What an agent should know of the repository before it is asked for anything.
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
if [ -f arch.spec ]; then
  echo "This repository is held to its arch.spec by \`linter\`. Before you add or move a file, ask its"
  echo "\`place\` tool what that may use; \`check\` runs on what you changed before you are done. Fix the"
  echo "code, not the spec. The skill arch:architecture has the rest."
elif [ -d .git ]; then
  echo "This repository has no arch.spec. If the person wants its architecture, layers or conventions"
  echo "written down and held to, \`linter\` does that: the skill arch:architecture says how to set it up."
fi
