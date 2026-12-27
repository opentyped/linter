# HTTP middleware · parse supplied values, let endpoints require them

## Where each check belongs

- Use the framework’s built-in HTTP decoders and encoders first. Keep custom adapters
  in the app until independent callers or several related operations justify a package
  such as `packages/httpio/`. A bearer extractor needs no knowledge of users.
- `packages/crypto/` can wrap a JWT library for signing and verification. Keep HTTP
  headers, status codes and session lookups out of it.
- `api/middleware/` owns application policy. Split session lookup, renewal, request
  tracing and error logging into separate modules. Wire their order in the API router.
- `api/extract` reads typed values from the request. A handler asks for `Session`,
  `Option<Session>` or neither. The endpoint declares its required scope.

## Follow one bearer token

1. Parse the header once. If absent, continue without a session. If supplied but
   malformed, reject it even on routes with optional authentication.
2. Verify the token and check session validity before attaching a trusted session
   to the request. Never treat decoded claims alone as proof of identity.
3. Missing session on a protected route or invalid credentials → 401.
   Valid session without the required scope → 403. Check access before body validation.
4. Renew only an eligible, verified session. Wrap the chain with tracing and error
   handling so early rejections are recorded without logging credentials.
