# Database schema changes

- Default to one `schema.sql` describing the current database. Edit it directly and test
  creation on an empty database. Avoid numbered scripts, migration runners and version tables.
- Introduce versioned migrations only when a team needs to coordinate upgrades across
  existing databases. Name the supported starting versions and test each upgrade.
- A schema change never authorizes a reset. Recreate only disposable databases.
  For retained data, plan a backup, conversion, verification and recovery before changing it.
