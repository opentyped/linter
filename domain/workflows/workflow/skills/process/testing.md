# Choosing the test boundary

- Send requests through the router in memory without opening a port. Assert the response.
- Add a unit test for branches the public entrypoint cannot exercise. Drop tests that catch
  only failures already covered through that entrypoint.
- Test database behavior against the real driver. Roll back each test where possible.
  Avoid building a second storage implementation solely for tests.
- Inject existing test drivers at startup. Fix time and randomness per test.
- In Rust, use integration tests for public behavior and doc tests for examples.
