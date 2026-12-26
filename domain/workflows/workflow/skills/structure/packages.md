# When to extract a reusable package

- Look for independent callers or several related operations. Leave a lone helper with its caller.
- Group by meaning. Paths and text need different operations even when both use strings.
- Use an established library's boundary as a guide. An HTTP package handles headers.
  The application decides who has access.
