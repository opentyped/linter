# How large each program is

Before the first file, these are answered, and the answers are what the layout holds:

1. Which layers there are, and how general each is.
2. How the software lives: started once or always on, on one machine or many, by whom.
3. How what goes wrong is told, and to whom.
4. Which domains there are, and how each is made.
5. How many programs: services and binaries.
6. What is in one repository, and what is apart.
7. Which libraries do part of the work already.
8. Which popular software does most of it already, to build on.
9. Whether services that talk over a network are needed at all.

- Cloud or local is the first difference. In the cloud it is mostly databases and HTTP; on a machine it is mostly a
  window and what people see, and a local program may keep much of the rest inside itself.
- A domain is as large as what changes together. Identity and notifications may be one service while both are small;
  when more gathers, each becomes its own: `identity/` with its `bin/`, `notifications/` with its `bin/` and `api/`.
- Who depends on whom is decided, and held: identity in the middle, the rest on it, and never a circle.
- A domain gathers what belongs together: identity is signing in, permissions, a second factor, getting an account back.
- Keep processes without state: what has to outlive one goes into the database.
- A detour to build a tool is no waste: what generates code or makes a new folder of the right shape pays back each
  time it is used.
