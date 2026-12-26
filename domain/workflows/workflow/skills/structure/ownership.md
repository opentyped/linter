# Who controls database writes

- Open the transaction around all writes that must succeed together. Nested calls join it.
- Keep persistence code beside its domain. Generate records from schemas and validate conversions.
- Name shared tables by domain and entity. Grant other domains read access through views.
- Before adding a queue service, check whether a PostgreSQL jobs table suffices.
  Store jobs in rows and use `LISTEN/NOTIFY` to wake workers.
- Introduce a storage interface only for a second implementation or a required extension point.
