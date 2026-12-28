# Whether this directory, or one above it, has a stopslop.spec: where `stopslop` looks for it too.
has_spec() (
  while [ ! -f stopslop/stopslop.spec ]; do
    [ "$(pwd -P)" != / ] && cd -P .. || return 1
  done
)
