#!/bin/sh
# What an agent should know of the repository before it is asked for anything.
. "$(dirname "$0")/spec.sh"
if has_spec; then
  echo "Resume with workflow_status. For new work use workflow_start with design for features or fixes,"
  echo "or refactor for structural changes (mode=review for assessment only)."
  echo "Use code_search or code_outline to find targets, then code_expand. Use code_impact before edits."
  echo "Check placement with arch_overview(path), dependencies with arch_dependencies(path) and changes with arch_check(paths)."
  echo "Only change stopslop.spec when the person requests it. See the skill stopslop:architecture."
elif git rev-parse --is-inside-work-tree > /dev/null 2>&1; then
  echo "This repository has no stopslop.spec. Only if asked to set up architecture, resume with workflow_status"
  echo "or use workflow_start with start_new for an empty project or start_existing for existing code."
  echo "Show the exact proposal and wait for human approval before applying it. See the skill stopslop:architecture."
fi
