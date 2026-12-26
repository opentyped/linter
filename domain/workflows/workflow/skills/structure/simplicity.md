# What can be removed

- Look for flags every caller sets alike, registries with one entry, unread outputs, unreachable
  fallbacks and guards against states the types exclude.
- For each cache, pool or parallel path, find the measured slowdown it fixes.
- Check whether one earlier decision eliminates repeated exceptions.
- Before merging implementations, find an input that distinguishes them. Merge only if the same
  requirement governs both.
- Compare what users lose, which branches disappear and what migration costs. Benchmark equivalent
  results under the same workload and cache conditions.
