---
template: process
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/definition.rs
  directories:
  - domain/workflows/workflow/skills
reviewed:
  domain/workflows/crates/workflow/src/definition.rs: 65e21ace99ee39c9
  domain/workflows/workflow/skills: 0d11f1276e00e36c
workflow_id: 4498595951097633
---
# Skill review notes

## Steps

### Batch 1 — applied for review

Each numbered note links to the current catalog. When merging skills, list retired IDs in `domain/workflows/workflow/aliases.yml` so copied tasks can still resolve them. Keep project definitions of those IDs intact. The [local review](../../../.stopslop/local/reviews/skills/batch-1/review.md) includes one patch per skill and task, search results and workflow coverage.

For the next batch, collect instructions first. Wait for the owner to request processing before delegating, reviewing or editing. Keep each change separately reviewable.

### Design for additions and removals

Every architecture decision should explain how to add or remove a feature without modifying existing features. Try both operations on a concrete example. Keep unavoidable edits small and identify which rule or dependency requires each one.

### Before adding or changing any skill

Check which words an agent can find. Search uses the title, description, instructions and tags. For older project skills without a title, check that the first line works as a search result.

1. Read the current skill and the proposed change. For a new skill, start with the problem it should solve.
2. Search the full skill catalog using embeddings. Search by the situation, intended action and example so different wording still finds related guidance.
3. Read the closest matches in full. Compare their instructions and examples with the proposal. Repeat this check for each change, including skills revised earlier in the batch.
4. Keep brief repetition when it helps a skill stand alone. When skills teach the same decision in the same situation, prefer one broader skill. Keep the clearest instructions and distinct examples, remove repeated material and update references to the merged skills. Keep separate skills when they serve different needs.
5. Choose one or more domains from the [fixed list](../../../domain/workflows/crates/workflow/src/definition.rs) for each skill. Each domain must cover at least two skills. Keep specific terms in the title, description or example. For instance, use `database` for transactions and `workers` for job delivery. Use both for saving an order and queuing its job together. The [domain index](../../../.stopslop/local/reviews/skills/batch-1/skills.md#domain-index) lists the skills in each.

For example, before adding the testing guidance in item 16, check whether an existing skill already explains which tests to keep and which to delete.

### Writing guidance

Each skill should make sense on its own. Use plain words, concrete instructions and short examples. Prefer language-neutral pseudocode. Cut anything that does not help the reader decide what to do.

Keep every skill and workflow language-neutral. Describe the behavior first. If language-specific examples are necessary, cover all supported languages together so one ecosystem never becomes the default.

Start with a situation the reader can recognize. Say exactly what to do and what result to expect. An example should show how to tell whether the rule was followed. Brevity alone does not make a skill clear.

### 1. Use one error package across the application

[`behavior/errors`](../../../domain/workflows/workflow/skills/behavior/errors.yml)

**Reference example.** Use the same error contract in service, adapter, task and caller guidance.

- Use one shared error package per project. Every application function that can fail returns the project's error type to its caller.
- Pass failures up to whoever started the work. That could be a worker, an API handler or a public function another application calls.
- Start with a small, stable set of gRPC-style classes. Add a class only when none fits. Use an optional reason for a more specific case.
- Wrap external failures where they occur. Keep the original cause private. When adding context, preserve the class, reason and structured details.
- Give callers a short, safe message and useful key-value details. For validation, include the field and the violated limit.
- Let the upper layer decide what to do. A worker can retry a safe read. An HTTP handler uses a shared mapping to return a status and public JSON. A library can pass the error to its caller.
- Show the difference between an unreachable service (`Unavailable`, HTTP 503) and confirmed absence (`NotFound`, HTTP 404). Use the project's error package as evidence for the examples.

### 2. Decide when to check prerequisites

[`behavior/lifecycle`](../../../domain/workflows/workflow/skills/behavior/lifecycle.yml)

**Working title.** Plan the process from start to finish. Establish prerequisites once, then rely on them.

- Decide which step is responsible for setup and what it guarantees when it succeeds. Later steps can depend on that guarantee.
- Keep each function focused on its job. Avoid repeatedly checking whether earlier steps ran or whether the inputs have properties already guaranteed by the caller.
- Write the minimum logic needed for the requested behavior. Skip unrequested validation, fallback behavior and convenience features. Every extra line has to be maintained.

**Example.** If the installer succeeds, the program is ready to run. The launcher should run it directly. It should never rerun the installer “just in case.”

### 3. Separate policy rules from workflow steps

[`behavior/procedures`](../../../domain/workflows/workflow/skills/behavior/procedures.yml)

**Deferred. Only tags changed in this batch.** First decide whether Stopslop should include flows at all. Revisit the skill once that question is settled.

### 4. Test for hidden failures and resource leaks

[`behavior/reliability`](../../../domain/workflows/workflow/skills/behavior/reliability.yml)

**Make the rule concrete.** When several database writes must succeed together, put them in one transaction. Commit only after every write succeeds. If any write fails, roll back and return the error to the caller.

**Example.** A transfer starts with $100 in account A and $20 in account B. Move $30 from A to B.

- If both writes succeed, check that A has $70 and B has $50.
- Force the credit to B to fail after debiting A. Check that A still has $100, B still has $20 and the caller receives the failure.
- Check cleanup separately. Use a connection pool with one connection. After each case, run another query through the pool. It should complete without waiting for a leaked connection.

Keep atomicity and cleanup distinct. A rollback protects the balances. Returning the connection lets the next operation run.

### 5. Resolve ownership decisions with the user

[`process/asking`](../../../domain/workflows/workflow/skills/process/asking.yml)

**Recommended split.** The skill teaches the agent how to propose an architecture. The workflow decides when to ask the developer and carries the decision into the next stage.

- Search the project's skills first. Use the project goal and the existing design to propose what should change, which part owns each responsibility and where its scope ends. Explain the tradeoff that matters to the developer.
- In interactive mode, discuss changes to those boundaries with the developer before implementation. They may know about longer-term plans that the code does not reveal.
- In autonomous mode, follow the decisions the developer has already authorized. Record assumptions separately from confirmed decisions. Decide later how to handle a new decision outside that scope and how the run mode is selected.
- Pass the proposed structure, ownership decisions, reasons and open questions to the next stage so the next agent can use them.

**Example.** A worker and an API handler both reserve seats. Propose that booking owns the rule that prevents double booking. Ask whether both callers must follow the same rule. Record the answer so the implementation stage knows where to enforce it.

### 6. Find unused code and behavior that adds little value

[`purpose/value`](../../../domain/workflows/workflow/skills/purpose/value.yml) · [`structure/extension`](../../../domain/workflows/workflow/skills/structure/extension.yml)

**Extend the existing review.** The `design`, `refactor` and `scope` workflows already run `evaluate/necessity` (Identify unnecessary features). It uses `purpose/value` to decide what users need and `structure/extension` to identify what a cut would affect.

Make two questions explicit in that review.

- **Can anything still reach this code?** For example, an old export function has no direct callers. Check command registration, scheduled jobs and external callers before proposing removal.
- **What would a user lose if we removed it?** For example, a report generator still produces a PDF on every run, but users only download CSV. Check whether anyone relies on the PDF or was promised it. Compare that benefit with the cost of keeping it.

For each candidate, explain what could go, what must stay and what evidence supports the recommendation. Flag uncertain cases for investigation. The review produces proposals only.

### 7. Carry types from the source to every consumer

[`process/compiler`](../../../domain/workflows/workflow/skills/process/compiler.yml)

**Proposed new title for “Catch contract changes across projects.”** Give developers and agents a way to find which callers break when a contract changes. Extend the compiler's reach across packages, languages and storage wherever the data has a known shape.

1. Identify where the data shape is defined and who owns it. Pick one source of truth.
2. Share its types directly where possible. Across languages or systems, generate the contract and consumer types from that source. Avoid maintaining a second copy by hand.
3. Trace the contract to every consumer. Record how to regenerate types and run each affected project's compiler or type checker.
4. Verify the connection with a concrete change. Rename a field at the source, regenerate types and check that callers still using the old name fail to compile. Update the callers and rerun the checks.

**API.** Generate an OpenAPI description from typed server handlers, then generate the TypeScript client's request and response types from it. With gRPC, generate both sides from the same protocol definition.

**Database.** Generate table types from the schema and use them in queries through Kysely or a typed ORM. After a migration renames `users.name` to `users.display_name`, the type checker should flag a query that still selects `name`.

**Local JSON.** When a file has a known shape, decode it into a typed structure. The decoder checks the actual file when it is read. The compiler checks how the application uses the decoded values.

### 8. Build database-backed services from the schema up

[`storage/schema`](../../../domain/workflows/workflow/skills/storage/schema.yml)

**New skill for server applications that own persistent data.** Use the database schema as the source of truth for stored data and relationships. Skip this pattern for libraries and applications that do not use a database.

1. Start with the requirements. Describe what a user must be able to do and which business rules must hold.
2. Identify the domains and packages. Decide who owns each rule and the data it needs.
3. Design the database schema before writing the models. Define the tables, relationships, keys and constraints that express those rules.
4. Generate the models from the schema. When storage changes, update the schema and regenerate the models.
5. Build each business use case by combining the models and any external clients it needs.
6. Expose the use case through an entry point such as a worker or an API handler. Keep the business decisions in the use case so both callers can reuse it.

**Example.** A customer wants a shipping quote for an order. The orders package owns orders and their items. Each item must belong to an order, so `order_items.order_id` references `orders.id`. Generate the two models. The quote use case loads the order and its items, calculates the shipment weight and asks a carrier's HTTP client for a price. An API handler can request a quote at checkout. A worker can use the same operation to refresh an expired quote.

### 9. Parse and validate settings once at startup

[`process/configuration`](../../../domain/workflows/workflow/skills/process/configuration.yml)

**Update the existing startup settings skill.** Every entry point should discover configuration errors before it starts work.

1. Load `.env` first so its values are available when settings are parsed.
2. Use an existing library to parse environment variables and command-line flags into one typed settings object. A command-line parser with environment support can handle both.
3. Validate all required values, types and allowed ranges together. If a required setting is missing or invalid, name the setting and stop before starting a server, worker or job.
4. Pass the validated settings to the components that need them. Read and parse each value once at startup.

**Example.** A worker requires `DATABASE_URL` and a positive `CONCURRENCY`. If the URL is missing or the worker receives `--concurrency 0`, it reports the configuration error before claiming its first job. Once startup succeeds, the job handler can rely on those settings.

### 10. Turn coding conventions into checks

[`process/conventions`](../../../domain/workflows/workflow/skills/process/conventions.yml) · [`process/compliance`](../../../domain/workflows/workflow/skills/process/compliance.yml)

Start with the project's requirements, existing research and relevant design skills. Propose the architecture to the developer and agree on what each directory, package and layer owns. Then choose Stopslop rules that enforce those decisions.

Write checks that apply to every package or file with the same role. A developer should be able to add or remove a conforming feature without editing unrelated code or updating a list of permitted names. Check both where a file lives and what it contains.

- **Models.** If the agreed convention puts a model, its collection and its database queries together, accept a new file that follows that structure. Flag a file in `models/` that contains only unrelated helpers, even if its name looks like a model.
- **Packages.** Allow new packages and let each package organize files inside `src/`. Check that the package belongs to a layer and follows its dependency rules. In this project, Standard covers general utilities close to the standard library, External covers reusable domain capabilities available to other projects, and Domain implements application-specific behavior.

Verify each check with a valid addition, its removal and a deliberate violation. The first two should pass without changing the rule. The violation should identify the broken architectural decision and explain how to fix it.

### 11. Find relevant project guidance

[`preload/main`](../../../domain/workflows/workflow/skills/preload/main.yml) and [`preload/subagent`](../../../domain/workflows/workflow/skills/preload/subagent.yml), section “Finding guidance”

**Always preload this skill.** Keep it in every agent's context, including subagents working on workflow tasks and agents working outside workflows. A project session starts with `preload/main`. A project delegate reads `preload/subagent` after claiming its assignment. Blind designers use only the brief and lessons the assignment supplies.

Before each task, search the project's skills by meaning using embeddings. Describe the work and the parts of the application involved. Select the relevant matches, read their full instructions into context and then begin the task. Repeat the search when the task changes.

**Example.** Before adding an API handler, search for guidance on handlers, service boundaries and error propagation. Read the matching skills before deciding where the business logic belongs.

### 12. Keep independent design separate

[`process/independence`](../../../domain/workflows/workflow/skills/process/independence.yml) · [`process/blind`](../../../domain/workflows/workflow/skills/process/blind.yml)

**Keep this skill separate from blind design for now.** Blind design determines what the designer may see. This skill explains how to produce an independent design that another developer can evaluate before anyone writes code.

1. Start a fresh agent for each design. Give it a short brief for one concrete thing, such as a package. Include the required behavior and constraints. Leave out existing code, suggested structures and other agents' proposals.
2. Name the concepts first. Use familiar standard-library types such as paths, files and maps as examples of clear responsibilities. Explain what each concept represents, what state it holds, how it is constructed and how it relates to the others. Say when an operation needs no state.
3. Sketch the file layout, usually one main structure per file. List each structure's public signatures and give each method a single, clear purpose. Stop before implementation.
4. Read the signatures as a caller. Can someone predict what each operation accepts, returns and changes? If a name needs invented words or a long chain of actions, reconsider which concept owns the work. Try a short, familiar name and document the precise behavior.
5. Save each proposal before sharing any alternatives. Compare the independent designs against the same requirements only after each is complete.

**Example.** Design a package that builds filesystem paths and creates missing directories. In `path`, a `Path` holds a location. Its `join(name) → Path` builds a new path without touching the disk. In `directory`, the stateless operation `Directory.ensure(path) → Result` creates missing directories and succeeds if the directory already exists. A caller can see which operation changes the filesystem.

### 13. Plan database schema changes

[`process/migrations`](../../../domain/workflows/workflow/skills/process/migrations.yml)

For an MVP or a project with one developer or agent, keep one current `schema.sql` beside the code that owns the database. Treat it as the source of truth for tables, relationships and generated models. Keep the records every fresh database needs in `seed.sql`. Tests can rely on those records.

When development data is disposable, edit the schema directly and recreate the database from those two files. For example, adding a table to a ten-table project means updating `schema.sql`. Use the same files to initialize a fresh deployment.

Introduce migrations when multiple contributors need to coordinate changes or an existing deployment needs to preserve data across upgrades. Keep the current schema easy to inspect in one place.

### 14. Start with a simple deployment

[`process/deployment`](../../../domain/workflows/workflow/skills/process/deployment.yml)

**New skill.** Agree on the deployment target with the user. For a new service, start with Docker Compose on one host, such as an EC2 instance. Keep the build and deployment files small and readable in a top-level `build/` directory.

Build the image locally. Export it with `docker save`, transfer it to the host, import it with `docker load` and start the service with `docker compose up -d`. A registry is another way to deliver the image. Consider a larger setup such as Kubernetes when the user's requirements call for it.

### 15. Keep shell scripts short and readable

[`process/shell`](../../../domain/workflows/workflow/skills/process/shell.yml)

**New skill and proposed separate lint rule.** Use shell for a few commands whose effects a reviewer can predict by reading them in order. When a script starts implementing a CLI, parsing structured data or coordinating complicated branches, move that logic into the project's programming language and use its existing tools.

For example, a short script can build and export a container image. In a Python project, use Python's argument parser for a deployment CLI with subcommands and options.

A separate linter check would require handling shell syntax. See the [examples and rule assessment](../../../.stopslop/local/reviews/skills/batch-1/lint.md).

### 16. Keep tests that cover complete behavior

[`process/testing`](../../../domain/workflows/workflow/skills/process/testing.yml)

**Dedicated testing skill.** Every retained test costs time to maintain. While the architecture is changing, use temporary tests to check the work. Once the design settles, keep tests that exercise meaningful behavior through the highest practical entry point, such as an API handler, worker or public library function. A change to an internal helper should rarely require rewriting those tests.

**Example.** Test a transfer through its handler using a real test database.

1. Start a test transaction and insert two accounts with known balances. Give the handler's dependencies the same database connection so they can see those records.
2. Call the handler directly. Check its response and read both balances from the database.
3. In a separate case, force the second write to fail. Check the returned error and verify that neither balance changed before cleaning up. The test's own rollback must not hide a partial update.
4. Roll back the test transaction after each case to leave the database clean.

Agents are free to write and run tests while developing. Decide separately which tests to keep. Every retained test adds maintenance work and consumes time in CI. Before keeping one, name the meaningful failure it catches that the existing suite would miss.

- Prefer integration tests that exercise a whole package through its public API. Keep them in the language's usual test directory.
- Keep a unit test when it covers substantial behavior or complex branching that is hard to verify by inspection. For example, try testing a parser through complete input files first. Keep a focused test if it isolates a difficult case such as an escaped quote at the end of a field.
- If an agent writes a temporary test for a small, obvious helper and it adds no lasting coverage, run it and delete it immediately afterward.

### 17. Detect regressions during refactoring

[`process/testing`](../../../domain/workflows/workflow/skills/process/testing.yml)

**Merged into item 16.** Record representative outputs and side effects before a refactor. Replay the same cases afterward. A second charge with the same response is still a regression.

### 18. Verify code review findings

[`process/review`](../../../domain/workflows/workflow/skills/process/review.yml)

**Retained with a narrower job.** Trace one suspected defect to a real caller. Seek evidence that would disprove it. Report the observed effect and identify anything still unverified.

### 19. Define the project goal with the owner

[`purpose/goal`](../../../domain/workflows/workflow/skills/purpose/goal.yml) · [`representation/overview`](../../../domain/workflows/workflow/skills/representation/overview.yml)

Keep the interview, but give it a consistent structure. Open with what the user wants to achieve in their domain. Reconsider the heading “Business case.” The goal should give every agent enough context to build and use a concise, high-level knowledge graph.

**Starting questions to refine with the owner**

1. Who is trying to accomplish what? Walk me through a real example.
2. What do they call the people, things and activities involved in that example? How do they relate?
3. What makes this difficult today? What should the project make possible?
4. What must users be able to do first? What can wait, and what is outside the project's scope?
5. What would we observe in that example if the project succeeded?

Follow up on unclear answers with concrete situations. Summarize the goal in the owner's words and check that it captures their intent. Refine both the questions and the answers over time as the project evolves.

Use the agreed goal to sketch the first knowledge graph. Connect the people, domain concepts, capabilities and intended outcomes from the example. Walk through it with the owner. Keep the graph small enough for a new agent to understand what users want without studying implementation details.

### 20. Choose when to add a type or function

[`representation/code`](../../../domain/workflows/workflow/skills/representation/code.yml) · [`structure/concepts`](../../../domain/workflows/workflow/skills/structure/concepts.yml)

Before adding a type or function, explain what it represents or does in the package's domain and why it deserves a name of its own. Use the vocabulary someone familiar with that domain would recognize.

- For an entity, choose a concrete noun such as `File` or `OrderBook`. Describe how callers construct it and what state it owns.
- For a collection, say what it holds and how callers use it. A suffix such as `Map` or `List` can help when the distinction matters.
- For a function, name the operation in the same vocabulary. A reader should be able to predict its purpose from the package, name and signature.
- Prefer one main structure per file. Each part of the path should narrow the subject enough for a reader to predict the file's contents before opening it.

**Example.** In an abstract syntax tree package, `ast.File` represents a parsed file and `ast.Declaration` represents a declaration in that file. A reader can predict what belongs in `ast/declaration`. What would `ast.Admission` or `ast/admission` contain? If the name leaves readers guessing, reconsider the concept, its name or the package it belongs in.

**Could someone use this concept on its own?** Aim to make most of its operations useful as public methods. Sketch how an outside caller would use each one without knowing the surrounding implementation. If a method only makes sense inside one caller, reconsider whether it needs to be a separate function.

Watch for files full of private helpers with long names, three or more arguments and bodies that are hard to understand in isolation. Look for a concept that owns the state and operations those helpers share. Keep one-off steps with their caller when extracting them adds no value.

**Example.** `Path.parse(text)` checks the path syntax once and returns a `Path` or an error. `Directory.ensure(path)` accepts that parsed value and ensures the directory exists. Skip syntax validation inside `ensure` because the constructor already guarantees valid syntax. Filesystem failures such as denied access still reach the caller.

Even if `Path` starts inside the graph implementation, a caller should be able to parse and use a path without constructing a graph. That makes it possible to move `Path` into a separate package later without redesigning its API.

### 21. Write runnable package examples

[`representation/examples`](../../../domain/workflows/workflow/skills/representation/examples.yml)

Require a runnable example for every Standard and External package. For application-specific Domain code, CLI commands and entry points, decide whether a standalone example would help a caller.

Put the example in the language's conventional examples directory or runnable documentation. Write it from an outside caller's perspective using only the public API and minimal dependencies. Show how to initialize the package, perform a meaningful operation and check the expected result.

**Example.** A package named `graph` should make clear what its nodes and edges represent. A general graph library might find the shortest route between cities. A code graph might show which functions call `sendInvoice`. A knowledge graph might trace a requirement to the capability it supports.

Read the example without opening the implementation. Can a new developer or agent tell what the package does, what the caller supplies and what comes back? If a simple example needs most of the application to run, revisit the package boundary.

### 22. Expose business use cases through a transport-independent service API

[`structure/ports`](../../../domain/workflows/workflow/skills/structure/ports.yml)

The service's public API is the set of operations other code can call directly. Each operation implements a business use case by combining models, libraries and other services. Give it ordinary inputs, results and project errors so a caller can use it without starting a server or constructing a network request.

Keep HTTP handlers, gRPC methods and GraphQL resolvers thin. Decode the request, pass the input and caller context to the same service operation, then translate its result or error into the protocol's response. Keep delivery concerns such as timeouts and safe retries in the transport layer.

**Example.** An identity service exposes `identity.scopesFor(userId)`. The identity package owns the rules for interpreting the user's scopes. An HTTP handler reads the user ID from the request, calls that operation and returns JSON. A gRPC method calls the same operation and builds a typed response. Another service can call the deployed identity service over the network or include the identity package as a dependency and call `scopesFor` directly.

**Check the boundary.** Can a worker get the same scopes without importing an HTTP handler? If the scope rules change, can you update them in one place and leave every transport untouched?

### 23. Draw domain boundaries around business rules

[`structure/domains`](../../../domain/workflows/workflow/skills/structure/domains.yml)

Teach the agent how to estimate a domain's scope before choosing a package name. Start with the immediate need, name a few likely related capabilities and work up to a familiar concept that covers them. When the scope is uncertain, prefer a broader, coherent package that can grow. Implement only what is needed today.

**Example.** Compare `hash` with `crypto`. The first name fits hashing alone. If the project also needs cryptographic randomness for generating UUIDs, consider whether `crypto` gives both operations a natural home. Check whether a caller would know to look there. A UUID parser used only for formatting identifiers may belong elsewhere.

**Check the boundary.** Can the next related capability fit without creating another tiny package or renaming the first one? Can you still explain what belongs outside the package? Split it later when distinct responsibilities or callers justify independent packages.

### 24. Add or remove a feature without changing existing ones

[`structure/extension`](../../../domain/workflows/workflow/skills/structure/extension.yml)

**Merged the addition and removal checks.** See item 42 for the replacement test. Treat easy removal as a design goal from the start.

Give each package, file and function a clear responsibility. Keep everything used exclusively by a feature together. Ideally, adding a feature means adding its files, and removing it means deleting those same files. Existing features should need no edits in either direction.

**Example.** Keep an HTTP login endpoint's handler, request and response types, and login-only middleware together. Deleting its file or directory should remove all of that transport code. Preserve the identity service and any middleware that other entry points still use.

**Check both directions.** Sketch the files needed to add the endpoint, then remove it. List every existing file that would need editing in either direction and anything left behind. If the architecture requires a separate route registration, keep that edit small. Reconsider the boundary if unrelated features must change or endpoint-specific code survives removal.

### 25. Decide when implementations can share an interface

[`structure/interfaces`](../../../domain/workflows/workflow/skills/structure/interfaces.yml)

Start with the standard library. Look for an existing contract for common operations such as reading bytes or formatting a value for display. If a type has an obvious, useful text representation, implementing the standard formatting interface can make sense from day one, even before a caller requires it.

For domain logic, identify the smallest operation a caller can use the same way across several types. Check that the operation means the same thing and makes the same promises for each implementation. One method may be enough. Give independent capabilities separate interfaces and combine them only where a caller needs both.

**Example.** A picker lists projects, folders and documents by name. Its `Named` interface needs only `name() → text`. A read-only folder can appear in the picker without implementing `rename()`. An editor that supports renaming can require that capability separately.

**Check the design.** Try adding another type to the picker. If it has to implement unrelated methods or return “unsupported,” narrow the interface.

### 26. Check whether a shared package could stand alone as a library

[`structure/packages`](../../../domain/workflows/workflow/skills/structure/packages.yml)

Use the standard library as the benchmark for packages in the Standard layer. A developer from another project should recognize the concept, understand the public API and be able to use it without learning this application's business rules.

Before extracting a package, sketch a call from an unrelated project. Then name a second operation that would naturally belong in the package and sketch its signature. Can both operations use the same vocabulary and types without depending on application-specific state? Use the second operation to test the design. Leave it unimplemented until needed.

**Example.** An HTTP I/O package might start with `bearerToken(headers) → token` to read a JWT from a request. Another service could use it with an opaque token. A natural companion is `setBearerToken(headers, token)` for outgoing requests. Deciding which permissions a token grants belongs to the identity service.

If the package only makes sense to its original caller, keep the logic there. Inline it when a separate abstraction adds no value.

### 27. Choose storage for the way the application runs

[`storage/engine`](../../../domain/workflows/workflow/skills/storage/engine.yml)

Ask where the data lives, which processes share it, which changes must commit together and what queries the application needs. Keep this decision separate from assigning checks to models and collections.

- For a cloud service, start with PostgreSQL. Consider whether its transactions, notifications, advisory locks and tables for key-value data cover the needs before adding another service.
- For a local application, consider SQLite. For an embedded component that mostly reads and writes by key, consider an embedded key-value store.
- For self-hosted PostgreSQL, plan query statistics from the start, for example with `pg_stat_statements`. Consider specialized extensions such as TimescaleDB when the workload calls for them.

### 28. Save work and enqueue its job atomically

[`storage/jobs`](../../../domain/workflows/workflow/skills/storage/jobs.yml)

When choosing a worker queue, ask what happens if the application stops after saving a record but before publishing its job. If the two must always exist together, a PostgreSQL queue can put both writes in one transaction.

**Example.** Insert an order and its fulfillment job in the same transaction. If either insert fails, neither record should remain. If the transaction commits, the job must still be available after a worker restarts.

Let workers claim available jobs without competing for the same row, for example with `FOR UPDATE SKIP LOCKED`. Use `LISTEN` and `NOTIFY` to wake workers after a commit. Workers should also check the queue when they connect because a notification can be missed. The stored job is the durable record.

### 29. Make database ownership visible

[`structure/ownership`](../../../domain/workflows/workflow/skills/structure/ownership.yml)

For a small database owned by one service, use simple table names such as `user` and `scope`. In a shared database with multiple domains, prefer a consistent prefix per domain, such as `identity_user`, `identity_scope` and `orders_item`. Introduce separate schemas only when they serve a purpose beyond naming.

Keep cross-domain foreign keys while the data shares a database. Choose one direction. For example, an order can reference an identity user. Identity should work without referring back to orders. Identify which links would need replacing if the domains moved into separate databases. Keep referential integrity until a real split or measured performance problem warrants a change.

### 30. Give database functions and triggers clear names and narrow responsibilities

[`structure/ownership`](../../../domain/workflows/workflow/skills/structure/ownership.yml)

Use a database function when it makes the overall code shorter and easier to follow. Keep it small and name its owning domain, action and resource. For example, `identity_create_user` creates a user. Give triggers a consistent `_trigger` suffix, as in `orders_notify_worker_trigger`. Capture these conventions in checks.

Prefer explicit writes and ordinary column defaults. Consider a trigger for a worker notification or a value that needs to be filled on write. Avoid chains of triggers that make it hard to predict what one insert changes.

### 31. Map each storage model to one table or view

[`structure/models`](../../../domain/workflows/workflow/skills/structure/models.yml)

A model represents one row and a collection holds rows of that type. When a reusable result combines several tables, define a view and give it its own model. Consider a materialized view when reading precomputed results is worth the refresh cost and the data can be slightly out of date.

**Example.** Keep separate user and token models. A `user_with_tokens` view can return one row per user with a JSON array of token metadata. The `UserWithTokens` model follows the view. Callers can read it directly without repeating the join or grouping rows in application code.

### 32. Keep database access functions small and predictable

[`structure/models`](../../../domain/workflows/workflow/skills/structure/models.yml)

Use the model's namespace and the same operation names across packages. Keep each function focused on one database operation.

- `users.db.get(id)` returns one user. A missing row returns the project's `NotFound` error.
- `users.db.find(filter)` returns a collection. No matches means an empty collection. A failed query still returns an error.
- Use `create` for one record, `createMany` for a batch, and `update` and `delete` for the corresponding operations. Follow the language's casing conventions.

### 33. Avoid repeating the package name in its members

[`representation/naming`](../../../domain/workflows/workflow/skills/representation/naming.yml)

Read each name as a caller would see it. Let the package, file or type supply the context once. Prefer `graph.Params` over `graph.GraphParams`, `graph/params` over `graph/graph_params` and `users.db.find` over `users.db.findUsers`.

If a symbol is re-exported where that context disappears, add a qualifier at the export when it helps callers. See the [current checks and gaps](../../../.stopslop/local/reviews/skills/batch-1/lint.md) for whole-word comparisons and re-exports.

### 34. Keep database operations atomic when used alone or together

[`structure/transactions`](../../../domain/workflows/workflow/skills/structure/transactions.yml)

Pass the database connection through the application. Where the language allows, use a small shared interface so the same function can accept a connection or an active transaction.

Use a helper such as `begin(connection, work)`. The callback receives the transaction to use for every query and nested call.

- With a plain connection, start a transaction. Commit when the callback succeeds. On failure, roll back and return the error.
- With an active transaction, call the callback with that same transaction. Propagate failures to the outer caller. Only the call that opened the transaction can commit or roll it back.

**Example.** Moving money between two accounts requires two writes to the accounts table. A payment also needs a ledger entry.

```text
transfer(db, amount):
    return begin(db, tx =>
        debit(tx, amount) or return error
        credit(tx, amount) or return error
    )

pay(db, amount):
    return begin(db, tx =>
        transfer(tx, amount) or return error
        ledger.record(tx, amount) or return error
    )
```

Calling `transfer` alone must leave both balances unchanged if the credit fails. Calling `pay` must also undo both writes if the ledger entry fails. The inner `transfer` cannot commit early.

### 35. Match a design pattern to a problem

[`structure/patterns`](../../../domain/workflows/workflow/skills/structure/patterns.yml)

**Recommendation after reviewing Hashinbox and language guides.** Keep the pattern catalog as a reference. Lead with a real decision. What has to vary? What must stay the same for callers? Sketch the simplest call and a second call with a different requirement. Try the language's built-in features first. Show the behavior a pattern buys and the point at which it becomes unnecessary.

**Decorator example from Hashinbox.** The RPC client must count logical batches, split oversized batches, pace outgoing requests and trace each send. Each wrapper accepts a client and exposes the same client operations. A caller submits one batch without knowing which wrappers are present.

```text
transport = Trace(Http())
limited = Throttle(transport)
client = Count(Split(limited, maxBatch = 2))
answers = client.batch([a, b, c, d, e])
```

With five successful calls, expect one counted batch, three paced and traced sends of sizes 2, 2 and 1, and five answers in order. Move the counter inside the splitter and it counts three sends. Pick the order from what you intend to measure. A one-off counter at a single call site can stay an ordinary call. See Hashinbox's `packages/rpc/src/node.rs`, `client.rs` and `decorators/counted.rs`.

**Same problem, different languages.** A client needs a URL. Most callers use defaults. Some override the timeout. These are illustrative calls.

| Language | Caller example | When to use it |
| --- | --- | --- |
| Go | `NewClient(url, WithTimeout(5*time.Second))` | [Functional options](https://google.github.io/styleguide/go/best-practices.html#variadic-options) are functions that configure the new client. Prefer a settings struct when callers usually pass the same group of values. |
| Rust | `Client::builder(url).timeout(limit).build()?` | A [builder](https://rust-lang.github.io/api-guidelines/type-safety.html#c-builder) lets callers configure several settings before construction. Keep a plain constructor when it suffices. |
| Python | `Client(url, timeout=5)` | A [keyword-only argument](https://docs.python.org/3/tutorial/controlflow.html#keyword-only-arguments) can express the override directly. |
| TypeScript | `new Client(url, { timeoutMs: 5000 })` | A [typed options object](https://www.typescriptlang.org/docs/handbook/2/objects.html#optional-properties) makes independent optional settings visible at the call site. |

**Two more decisions.** In Rust, consider a [macro](https://doc.rust-lang.org/book/ch20-05-macros.html) when syntax or code generation matters, such as deriving implementations for many types. Prefer a function or generic for ordinary shared logic. For a sorting strategy, [Python's key function](https://docs.python.org/3/howto/sorting.html#key-functions) shows how a caller can select case-insensitive ordering with `sorted(names, key=str.casefold)` without creating a class for each order.

### 36. Lock the shared resource only when concurrent changes can conflict

[`storage/locking`](../../../domain/workflows/workflow/skills/storage/locking.yml)

Start by naming what could go wrong if two operations overlap. Choose one resource that covers the whole decision. If several orders draw from the same user's balance, locking each order separately leaves the balance exposed. Use the user ID as the common lock key for all operations that compete for those funds.

When workers and services share PostgreSQL, prefer coordinating through the database. Consider a conditional update for a single change, a row lock with `SELECT … FOR UPDATE` for a decision based on a stored row, or a transaction-scoped advisory lock for a shared logical key. Every competing writer must follow the same locking protocol. Acquire the lock before reading the state used to decide, then hold it through the update until commit or rollback.

**Example.** A user has 100 available. Two requests each try to reserve 70. One succeeds. The other waits, sees 30 remaining and declines the reservation. A request to list markets and an order from another user should both proceed without waiting for that user's lock.

### 37. Trace a request across the application with structured logs

[`behavior/observability`](../../../domain/workflows/workflow/skills/behavior/observability.yml)

For cloud services, use an established logging and tracing library for the language. At the request entry point, continue the incoming trace or start a new one. Carry the trace context through use cases, database calls and outgoing service requests.

Write structured key-value events to standard output. Use consistent fields such as `trace_id`, `level`, `operation` and `duration_ms`. A developer should be able to filter by one trace ID and follow a request from the handler through its database queries and calls to other services.

### 38. Monitor slow queries at the database pool

[`behavior/observability`](../../../domain/workflows/workflow/skills/behavior/observability.yml)

Configure the connection pool from the database URL at startup. Run a simple query such as `SELECT 1` through the pool so a connection failure surfaces before the service accepts work.

Use the database driver's query completion hook to measure each query. Include the trace ID, duration and parameterized SQL or query name. Keep credentials and sensitive parameter values out of logs.

- Log routine queries at debug level. At info level, omit them.
- When a query exceeds the configured slow-query threshold, emit a warning to standard output so monitoring tools can pick it up.

**Example.** With a 500 ms threshold and info logging, a 30 ms query stays quiet. A 780 ms query produces one warning with enough context to find the request that triggered it.

### 39. Choose a portable UI and generate its service client

[`structure/client`](../../../domain/workflows/workflow/skills/structure/client.yml)

Prefer a web UI for portability. React, Vite and TypeScript are the default starting point. Use a mature, customizable component library such as Material UI for production applications. Reserve hand-built HTML, JavaScript and CSS alone for small prototypes.

Generate the API specification from the service endpoints and the typed client from that specification. Use the client from pages and components that load or change data. See item 7 for how to check both sides after a contract change.

Plan API compatibility around how clients ship. A web UI served alongside its API can often update with the server. An installed mobile app may keep calling an older contract for months. Decide which versions the service must support before changing that contract.

### 40. Keep UI code with the pages that use it

[`structure/components`](../../../domain/workflows/workflow/skills/structure/components.yml)

Use the framework's routing conventions to group pages by domain. Put components, reusable code, hooks and state at the narrowest scope shared by their callers. Use `_components`, `_lib`, `_hooks` and `_store` so these folders sort together. Repeat them at the application, domain or page level as needed.

- **Application.** Keep shared controls such as buttons in `_components` as extensions of the component library. Use `_lib` for general packages such as math functions. Keep layout state such as sidebar visibility in an application-wide store, for example with Zustand.
- **Domain.** Group authentication routes under `app/(auth)/`. Put controls shared by sign-in and registration in `app/(auth)/_components/`. Keep state shared only by authentication pages in `app/(auth)/_store/`.
- **Page.** Keep a control used only on the sign-in page in `app/(auth)/sign-in/_components/`.

Check the dependency direction by removing the authentication route group in a design exercise. Its pages and private code should disappear together. Shared controls and unrelated pages should still work.

### 41. Separate server-only code from browser-safe UI code

[`structure/rendering`](../../../domain/workflows/workflow/skills/structure/rendering.yml)

For a client-only application, the source root is the shared UI scope. For a server-rendered application, distinguish the server project root from the UI under `app/`. Use the framework's server and client boundaries to enforce the distinction.

- Reserve root `_lib/` for server-only code such as database access and private configuration.
- Put code that both server and browser may use in `app/_lib/`. Keep shared UI controls, hooks and layout state under `app/` too. Mark client boundaries where interactive behavior begins.

**Example.** A server component can load a user through root `_lib/` and pass a display name to an interactive menu. Both can import a name formatter from `app/_lib/`. Check that the menu cannot pull the database client into the browser bundle, even through an indirect import.

### Architecture and reliability exercises

The [original research packet](../../../.stopslop/local/reviews/skills/architecture/review.md) proposed six new skills and four revisions. All ten exercises are now in the catalog.

### 42. Design around what is likely to change

[`structure/extension`](../../../domain/workflows/workflow/skills/structure/extension.yml)

Before drawing a module boundary, name the design decision most likely to change. Give one module responsibility for it. Ask which callers would have to change if tomorrow's decision were different.

**Try a replacement.** Item 24 checks whether a sibling can be added and removed. Also try moving document storage from disk to a bucket. The CLI and UI should both keep calling `documents.read(id)`. If each constructs a path, move that decision into the storage module. Sketch the replacement without building an unused second driver.

[Parnas’s module comparison](https://www.cs.lafayette.edu/~gexia/cs301/resources/parnas.html) and [Ousterhout’s lecture on modular design](https://web.stanford.edu/~ouster/cgi-bin/cs190-winter18/lecture.php?topic=modularDesign) give two tests. Which decision is hidden, and how much work can the caller do without knowing it?

### 43. Establish ownership of state

[`structure/state`](../../../domain/workflows/workflow/skills/structure/state.yml)

For each important stored value, identify who may change it, which copy is authoritative, what can be reconstructed and what to do when two copies disagree.

**Try a stale copy.** In [Stopslop’s storage map](../../../.stopslop/documents/code/state.md), the file in the working tree is the current document, including uncommitted edits. A search index can lag behind it. In a disposable checkout, let an old indexing job finish after a new edit. The document must keep the edit and the refreshed index must find it. Git can restore committed versions. Reindexing cannot reconstruct local run history or activity logs.

Use [Kleppmann’s discussion of derived data](https://martin.kleppmann.com/papers/stream-processing.pdf#page=54) to separate records that need their own recovery plan from copies that can be regenerated.

### 44. Design operations for interruption and repetition

[`behavior/retry`](../../../domain/workflows/workflow/skills/behavior/retry.yml)

Determine what a caller should do if work stops halfway, a response is lost or the same request arrives twice. Give the caller a way to discover the outcome before repeating a change.

**Try a lost reply.** [Starting a Stopslop run](../../../.stopslop/documents/code/workflows.md#checks) can save the run before the caller sees an error. Check history first. If it is unavailable or ambiguous, pause. A second start could create another run.

For a new API that promises safe retries, store a caller’s request ID and result with the change. Two simultaneous attempts at the same import must return the same job. A fresh request ID can intentionally create another job. This is a proposed design for the example API.

[Saltzer, Reed and Clark](https://web.mit.edu/saltzer/www/publications/endtoend/endtoend.pdf#page=5) explain why message delivery alone cannot establish that the application completed its work. [AWS’s retry examples](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/) cover delayed requests and reuse of a request ID with changed inputs.

### 45. Define valid state transitions

[`behavior/transitions`](../../../domain/workflows/workflow/skills/behavior/transitions.yml)

Name each state a business operation can enter. Decide who can move it to the next state, what must be true first and which effects cannot be undone. Give one owner responsibility for enforcing those decisions.

**Try a stale approval.** An author submits revision 7 and then writes revision 8. A reviewer approving 7 cannot publish 8. Have the operation that publishes check the actor, state and revision together. Run the same case through the worker and API. Neither should emit a publication event for the stale approval.

Use [Evans’s aggregate guidance](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf#page=23) to put the rule in one place. Borrow the event, condition and target from [the W3C transition model](https://www.w3.org/TR/scxml/) to write a small table. A table is enough for the exercise. Whether to keep the separate Flow skill in item 3 remains open.

### 46. Design for capacity and overload

[`behavior/capacity`](../../../domain/workflows/workflow/skills/behavior/capacity.yml)

Estimate the normal workload, try ten times that load and identify the first resource that runs out. Decide how much work may wait, what the system can defer and what users must still be able to do.

**Try a larger graph.** The [Code graph](../../../.stopslop/kg/Code.yaml) had 243 nodes and 869 relationships at review time. Compare it with a synthetic graph of 2,430 nodes and 8,690 relationships on the same device. Measure loading, layout and input-to-paint time separately. If redraws fall behind, combine obsolete pointer updates. Keep the whole graph, the current layout rules and every accepted edit.

[SEI’s scenario analysis](https://www.sei.cmu.edu/library/scenario-based-analysis-of-software-architecture/) and [Google’s capacity exercise](https://sre.google/workbook/non-abstract-design/) turn “large” into a workload. Use [Handling Overload](https://sre.google/sre-book/handling-overload/) to decide which work may wait, be combined or be refused. These are proposed trials, with no benchmark results assumed.

### 47. Define failure boundaries

[`behavior/availability`](../../../domain/workflows/workflow/skills/behavior/availability.yml)

Before implementation, decide which user actions must remain available when a dependency fails, which can run with reduced functionality and which must stop.

**Try two outages.** [Search can fall back to text](../../../.stopslop/documents/guide.md) when the embedding model is unavailable. Make that visible to the agent doing the lookup in item 11. A [required check that cannot start](../../../.stopslop/documents/workflows/activity.md) must block the affected work. Silence cannot count as success.

Try a stalled dependency as well as an immediate error. Verify that unrelated reads still finish and normal service resumes after recovery. See [Nygard’s integration failures](https://media.pragprog.com/titles/mnee2/antipatterns.pdf#page=7) and [Google’s account of cascading failures](https://sre.google/sre-book/addressing-cascading-failures/).

### 48. Learn from architectural mistakes

[`process/conventions`](../../../domain/workflows/workflow/skills/process/conventions.yml)

When the same mistake recurs, find the decision that allowed it. Decide whether to change the architecture, a type, a lint rule, a workflow or a skill. Prefer a design that makes the recurring mistake impossible when that design is simple.

**Try the correction on a new feature.** If agents keep adding unrelated helpers to `models/`, first check whether they received the existing guidance. If the agreed architecture requires a model per file, try a real model with queries and a file of date helpers named `order`. The latter should fail for its contents. Record who will check the fix. After owner review, give another agent a different model to add without a reminder.

This extends item 10 and [the project Goal](../../../.stopslop/documents/goal.md#growth). [Google’s postmortem examples](https://sre.google/workbook/postmortem-culture/) emphasize assigning preventive work and checking its outcome. [OpenAI’s account of agent feedback](https://openai.com/index/harness-engineering/) illustrates when to move a repeated correction into a check.

### 49. Give callers useful operations

[`structure/isolation`](../../../domain/workflows/workflow/skills/structure/isolation.yml)

Let callers choose what they want to do. Hide the details of doing it. When several callers coordinate the same sequence of private steps, give them a single operation. Keep the decisions that differ with each caller.

**Try two callers.** A keyboard shortcut deletes one character. A batch editor deletes a matched phrase. Both can call `text.remove(start, end)`. Document the units and whether the end is included. With zero-based character positions and an exclusive end, `remove(1, 3)` turns `abcd` into `ad`. A reader should be able to predict that result without opening the implementation.

[Ousterhout’s second-edition extract](https://web.stanford.edu/~ouster/cgi-bin/aposd2ndEdExtract.pdf) also asks whether splitting a method actually makes the work easier to follow. Apply that to items 20 and 26. Expose useful operations. Keep related steps together when splitting them forces the reader to reconstruct the same logic across several helpers.

### 50. Set a reliability target for one user action

[`purpose/reliability`](../../../domain/workflows/workflow/skills/purpose/reliability.yml)

Choose an outcome users can observe. Agree on which attempts count, what success looks like, how long it may take and the period being measured. Decide who acts if the team misses the target.

**Try a blank screen.** Suppose 99% of graph opens over 28 days must show the requested revision and accept input within two seconds. A blank canvas after a successful HTTP response fails. Count one attempt per open, even if a background retry succeeds. With 10,000 attempts the budget is 100 misses. If 130 miss, the success rate is 98.7% and the team is 30 over budget.

Use [Google’s workbook on service level objectives](https://sre.google/workbook/implementing-slos/) and its [example error budget policy](https://sre.google/workbook/error-budget-policy/) to agree on a response. These numbers illustrate a decision for an owner to make.

### 51. Recognize when the same word has different meanings

[`structure/domains`](../../../domain/workflows/workflow/skills/structure/domains.yml)

Ask two people what decision a shared term lets them make. When their answers depend on different inputs, define the word inside each domain and identify what actually crosses the boundary.

**Try a changed destination.** Booking needs a route that satisfies the new destination and deadline. Tracking needs to preserve where the shipment has already been. Share the shipment ID. Verify a route can exist before departure and a later reroute cannot erase the recorded departure.

[Evans’s context maps](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf#page=36) and [the cargo sample](https://dddsample.sourceforge.net/apidocs/se/citerus/dddsample/domain/model/cargo/Cargo.html) inform this exercise. Compare two models with a single model that distinguishes planned and observed movements. Use the simplest design that preserves both, even within a single process.

### Architecture and reliability reading list

Start with the lost reply in item 44, the slow dependency in 47 and the user-visible target in 50. Try each example on one operation before proposing new infrastructure. The exercises above draw on the linked papers, excerpts, chapters and sample code. The book links provide further reading.

| Book | Where to apply it |
| --- | --- |
| John Ousterhout, [A Philosophy of Software Design](https://web.stanford.edu/~ouster/cgi-bin/book.php) | Compare two public APIs for the same callers in 42 and 49. |
| Martin Kleppmann and Chris Riccomini, [Designing Data-Intensive Applications, 2nd edition](https://martin.kleppmann.com/2026/03/24/designing-data-intensive-applications-2e.html) | Identify the authoritative record and follow an interrupted write in 43 and 44. |
| Michael T. Nygard, [Release It!, 2nd edition](https://pragprog.com/titles/mnee2/release-it-second-edition/) | Trace how a slow call can occupy all the workers in 46 and 47. |
| Eric Evans, [Domain-Driven Design](https://www.informit.com/store/domain-driven-design-tackling-complexity-in-the-heart-9780321125217) | Choose which model can change a record and where words change meaning in 45 and 51. |
| Len Bass, Paul Clements and Rick Kazman, [Software Architecture in Practice, 4th edition](https://www.informit.com/store/software-architecture-in-practice-9780136886020) | Compare designs against the same change and load scenarios in 42 and 46. |
| Google, [Site Reliability Engineering](https://sre.google/sre-book/table-of-contents/) and [The Site Reliability Workbook](https://sre.google/workbook/non-abstract-design/) | Practice overload, dependency failure, follow-up and service targets in 46–48 and 50. |

**Papers and articles to keep with the exercises**

- David L. Parnas, [On the Criteria To Be Used in Decomposing Systems into Modules](https://www.cs.lafayette.edu/~gexia/cs301/resources/parnas.html). Compare the callers affected by the same replacement.
- Jerome H. Saltzer, David P. Reed and David D. Clark, [End-to-End Arguments in System Design](https://web.mit.edu/saltzer/www/publications/endtoend/endtoend.pdf). Identify which participant can confirm the outcome.
- Gregory Abowd, Len Bass, Paul Clements and Rick Kazman, [Scenario-Based Analysis of Software Architecture](https://www.sei.cmu.edu/library/scenario-based-analysis-of-software-architecture/). Write down the workload and the response that would disqualify a design.
- AWS Builders’ Library, [Making retries safe with idempotent APIs](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/). Distinguish a repeated delivery from a deliberate second request.

## Checks

### Review Batch 1

- For each retained test, trace the real entry point to the last observable effect. Name the distinct failure it catches, any replaced dependency and why the test earns its cost. In `evaluate/tests`, compare extending a public scenario with keeping a focused test.

- In **Skills**, choose the `database` tag. Use **By intent** with “save the order and queue a job together”. Open `storage/jobs` and check its rollback and worker restart example.
- In **Tasks**, open `design/behavior`. Compare a second writer with a retry after a lost response. The task assigns both `storage/locking` and `behavior/retry`.
- Preview a project assignment and a brief-only assignment. Each receives discovery guidance once. Project agents can search for additional lessons. Isolated agents rely on their supplied material.
- Item 3 remains deferred. Item 5 leaves the mode selector open. The proposed lint rules in items 15 and 33 need separate design decisions.
