# TypeScript

- A package of the workspace is a border: `"packages/*"`. Within one, folders are, held by `uses`.
- Components that know nothing of the product (`button`, `modal`) are `std`; those that show something of it
  are of its domain.
- What asks a server is in one place: `confine "fetch" { to "api" }`.
- An `index.ts` that passes everything on hides who uses what: `opens` finds it.
- `tsc`, `eslint` and `prettier` are rules: let them run as the project has them.
