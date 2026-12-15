# Whether this directory, or one above it, has an arch.spec: where `linter` looks for it too.
has_spec() (
  while [ ! -f arch.spec ]; do
    [ "$(pwd -P)" != / ] && cd -P .. || return 1
  done
)
