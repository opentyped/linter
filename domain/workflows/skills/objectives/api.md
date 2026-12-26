# What others call

- A transport is a way to call functions that can be serialized. HTTP, gRPC and JSON-RPC are no different from a
  dependency whose public functions one calls.
- The surface says what others need of the service, and nothing of how it does it. Most of the logic is in the domain
  and its work; a handler that decides something of the domain is in the wrong place.
- A client is generated, never written by hand: OpenAPI or protobuf say the surface once, for both sides.
- One service may call another directly, as a dependency, where both are built together.

Routes:

- Plural nouns: `/events`, `/markets`, `/orders`.
- No verbs: `POST /calculation`, not `/calculate`. Create, read, update and delete cover most of it.
- A verb is rare, and then on purpose: `/auth/in`, `/auth/out`, `/auth/register`.
- Where calls are what is wanted, it is RPC in the protocol, as JSON-RPC, and not verbs strewn over routes.
- What a domain cannot do becomes a transport's code in one place: see what kinds of errors there are.
