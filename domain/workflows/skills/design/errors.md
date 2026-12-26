# What can go wrong

Errors grow into a problem when nobody says what they are. Each says two things:

- **Its kind**, one of a few, as gRPC has them: not found, conflict, invalid data, not allowed, not available, input and
  output, and what was not expected.
- **Its reason**: what happened, in words of the domain, with what it was about.

- The kinds are one list for the whole program. Each has its code in each transport, in one place: not found is 404,
  conflict is 409, and a server says so the same way for everything.
- Code that cannot do something says which kind it is; it does not decide what the user sees.
- An error is not turned into another without its reason: the first one stays inside the next.
- An error that is caught and replaced by something that looks like an answer is the worst of all: it works, wrongly.
