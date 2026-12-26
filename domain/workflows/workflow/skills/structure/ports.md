# Keeping drivers interchangeable

- Expose only the standard operations callers use. For `images.get(key)`, select disk, bucket
  or memory at startup. Check libraries that support multiple backends first.
- Implement caching, limits and retries behind the same interface. Check that cache hits still
  require authorization.
- Swap drivers or remove a wrapper. Any required domain edit exposes a driver dependency.
