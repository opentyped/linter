# What belongs in an API handler

- Translate requests and map errors once per transport. Move decisions shared by HTTP and RPC
  callers into the domain.
- Use plural collection paths such as `/orders`. For commands, specify which failures permit retry.
- Generate clients from the same OpenAPI or protobuf contract the server implements.
- Keep each endpoint's request, validation, encoding, response and handler together.
  Extract only code a second endpoint uses. Removing the endpoint should remove its entire API
  contract and leave shared domain resources intact.
