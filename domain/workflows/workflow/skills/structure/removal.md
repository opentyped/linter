# What disappears with a feature

- Name the boundary being removed: one action, a resource, a transport or a whole capability.
  Ask of each dependency, “What requirement survives without this feature?”
- Remove everything owned solely by that boundary. Trace registrations, callers, types,
  configuration, generated clients, tests and documentation. Regenerate derived files.
- Preserve independent models, stored data and shared behavior, even when the removed
  entrypoint was their last caller. A data deletion needs separate authorization.
- Example: retiring `POST /v1/session` removes its route, request validation, handler,
  response mapping, OpenAPI operation, generated call and login-specific UI.
  Keep the user model, user records and authentication used by other endpoints.
