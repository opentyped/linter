# REST APIs · one file per resource

## Server layout

- Use an established HTTP server with a thin router that keeps the language’s usual
  request and response types. Examples include Go `net/http` with Chi, Rust Axum
  and TypeScript Express.
- `api` assembles the router, middleware order, shared limits and OpenAPI metadata.
  Build `api/state` once at startup. Store shared handles there, such as a database
  pool or job queue. Keep per-request identity on the request.
- `api/routes` merges resource routers. A new resource adds one module and one
  registration. Removing it drops its routes and OpenAPI operations together.

## Resource ownership

- Use HTTP methods for actions and plural resource nouns for collections, usually backed
  by tables. Nest only when the parent scopes the child: `/prefix/noun/{id}/noun`.
- Keep sibling actions in one file. `routes/wallets.rs` owns list, create and read.
  `routes/wallet_transactions.rs` owns `POST /v1/wallets/{id}/transactions`.
  Qualify a nested resource by its parent when another resource also exposes transactions.
- Each resource exports `routes()`. Register methods sharing a path together.
- Keep each action’s path, query, request, validation, response, handler and OpenAPI
  declaration together. Use action names such as `CreateRequest` and `CreateResponse`.
  Keep shared filters local to the resource. Promote shapes reused across resources
  to shared models. Reuse common cursor paging separately from resource filters.

## REST naming conventions

- Pick one verb per operation. For example, GET uses `list` for a collection and
  `read` for one resource, POST uses `create`, PUT uses `put`, PATCH uses `patch`
  and DELETE uses `delete`. Keep the resource name in the module.
- Derive private body names from the handler. For `create`, use `CreateRequest`
  and `CreateResponse`. Reuse a shared model directly when it is the wire type.
  Omit body types for bodyless operations. Keep public schema names unique and stable.
- In Rust, apply `rest` to utoipa resource files in `arch.spec`. List allowed verbs
  by method and shared types by role. Scope `unique` to the file for private body
  names. Verify that a renamed handler and a mismatched response each fail lint.

## Request flow

- Declare required or optional session access in the handler. Middleware supplies
  the checked session when present.
- Check the operation’s scope before reporting input errors. Reject unknown body fields.
  `CreateRequest.validate()` checks input without I/O and names the invalid field.
- Convert the request to domain input, call one use case and map its result to HTTP.
  Keep business decisions in the domain. For example, a wallet creation result can
  distinguish a new wallet (201) from an existing wallet (200).

## OpenAPI

- Build the router and OpenAPI document from the same annotated handlers. Give each
  operation a stable ID and each public schema a unique name. Document parameters,
  defaults, nullability, scopes, success and error responses, and retry effects.
- Serve the document at `/openapi.json` and export the same contract without starting
  a server. Version the exported document alongside the API.
- Prefer generation when a library supports the framework and preserves the wire format.
  Check optional versus nullable fields, parameter encoding and typed error responses.
- **Rust server** — use `utoipa` with `#[utoipa::path]` on handlers and `ToSchema` on
  request and response types. With Axum, register handlers through `utoipa-axum`’s
  `OpenApiRouter` so each route also contributes its OpenAPI operation.
- **TypeScript server** — use [opentyped/oapi](https://github.com/opentyped/oapi)
  to generate OpenAPI from route annotations and TypeScript models.

## Generated clients

- For each supported language, prefer an existing OpenAPI generator that preserves
  the contract. Generate models and typed operations from the same exported document.
- Put each distributable client in `apps/<app>/clients/<language>/`, e.g.
  `apps/server/clients/go/` or `apps/server/clients/rust/`. Keep its package manifest,
  transport and tests beside the generated files. A UI-only client can live in the UI.
- Keep base URL, credentials, retries and transport configuration outside generated
  files. Regeneration must replace obsolete operations without touching handwritten code.
- **TypeScript** — run `oapi-tsgen openapi.json -o openapi.d.ts` from
  `@opentyped/oapi-tsgen`. Use the generated schema with `createClient<schema>()`
  from `@opentyped/oapi-fetch`. Alternatives include Orval and
  `openapi-typescript` with `openapi-fetch`.
- In CI, regenerate and build each client. Test the same requests and responses
  across languages. Fail on stale contracts or checked-in generated files.
- For Protobuf APIs, generate clients directly from the `.proto` files.
