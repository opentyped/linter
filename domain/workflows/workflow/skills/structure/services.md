# When to split a service

- Prefer direct calls when both sides ship together. Split for independent deployment, scaling,
  lifetime or failure isolation.
- For separate releases, check how an old client handles a new server and a request that times
  out after the server commits.
- Store progress where another instance can resume. Keep disposable caches local.
