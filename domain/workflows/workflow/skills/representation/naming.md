# Naming files and collections

- Drop context already in the path. Use `order/line` instead of `order/order_line`.
- Each child names a part, kind, operation or result of its parent. Split `utils` by responsibility.
- Use plurals for lists and `Map` for keyed collections. Distinguish single lookups from searches.
- For a one-file directory, check whether the file duplicates a sibling, belongs in the parent
  or has independent callers that justify the boundary.
