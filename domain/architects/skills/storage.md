# How things are kept

- An entity and how it is kept are two. Storage takes entities and gives them back: entity → row → storage → row →
  entity, or entity → storage → entity where the storage allows it.
- Where it can be, the database is what is true: the entities are generated from its schema, and that speeds up the
  work a lot. JSON to types, schema to types, OpenAPI to a client: generate what a tool does better.
- Each entity has three things, in one folder: itself, a list of them that can do what lists do, and how it is kept.
- Each service will have a database of its own, one day. So each table is named by its domain, then a singular noun:

  ```
  identity_user     →  identity/user/{entity, collection, storage}
  identity_picture  →  identity/picture/...
  identity_token    →  identity/token/...
  ```

- What joins several entities is a view in the database, and the view is a model of its own: `identity.Profile` is
  `user` with `picture`.

An interface for storage, or none:

- A second kind of storage that is really needed, or a library others will plug their own into, is a reason for one.
- Testing is not: a test runs in a transaction that is rolled back, against the real database.
- Without those, the entity is kept directly. With one: `user/entity.rs`, `user/storage.rs` the interface,
  `user/storage_pg.rs` what Postgres does.

Postgres is often enough:

- A job queue is a table with `LISTEN`/`NOTIFY`, and no other server.
- `pgvector`, TimescaleDB and `pg_stat_statements` before another database.
- A function in the database is no fault.
- A transaction is taken by who needs one, and joined by whoever is called inside it: one `begin` that runs the work in
  the transaction it is given, or opens one and commits or rolls it back. Two functions that both begin run as one.
- State is kept in the database, not in memory or files of a process: that is what lets it be restarted, and run twice.
