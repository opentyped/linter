# What each level holds

From the outside in. Each may use only those further in; nothing uses an entrypoint.

- **Entrypoint**: where it starts, one for each program: `apps/*`, `cmd/`, `src/bin/`, as the language has it. It reads
  the environment and the flags, makes what is concrete, and puts the rest together like bricks: servers, a window,
  a database. It stays one piece until it is plain that it grows too large.
- **Surface**: how others reach it: HTTP, gRPC, JSON-RPC, a CLI. It turns what comes in into calls of what is further in,
  and back. Thin: no decision of the domain is made here. A folder of its own, as `api/`.
- **Work**: what is done with several entities, or several domains, for one goal: register a user, close a month. A
  folder of its own in its domain, as `usecase/`. What has no goal of the domain is no work, but a package.
- **Domain**: the entities, what lists of them can do, and how they are kept. The hardest to get right, and the most
  worth it.
- **Packages**: what could be taken to most other projects of the field and be of use there: a JWT library, an HTTP
  client that retries, a client of a payment provider. They know nothing of the app, and seldom of each other.

In arch.spec, packages are `std` or `external`, the domain and its work are `domain`, the surface and what starts it
are `entrypoint`. The direction is always inward: `cmd → api → usecase → domain → packages`.

- A library is the same without the outer rings.
- What has no place in these is not classified yet: `utils/` and `helpers/` are where that ends up. `utils/utils.sin()`
  is worst, `utils/math.sin()` better, `packages/math.sin()` right.
- Follow the language: `src/bin/` in Rust, `cmd/` in Go.
