# Choosing the test boundary

- Send requests through the router in memory without opening a port. Assert the response.
- Add a unit test for branches the public entrypoint cannot exercise. Drop tests that catch
  only failures already covered through that entrypoint.
- Test database behavior against the real driver. Roll back each test where possible.
  Avoid building a second storage implementation solely for tests.
- Inject existing test drivers at startup. Fix time and randomness per test.
- In Rust, use integration tests for public behavior and doc tests for examples.

## REST contract checks

- Enumerate OpenAPI operations and keep an explicit list of public routes. Exercise every
  protected route without a session (401) and every scoped route with insufficient
  permissions (403). Use valid path values so routing errors cannot mask the result.
- Exercise the handler through the router with a real test database and scripted external
  services. Check status, body and persisted effects, including retries.
- Compare the router’s OpenAPI document with the exported copy. Regenerate the client
  and type-check its UI callers to catch removed operations and changed response types.
