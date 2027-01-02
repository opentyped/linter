---
template: objective
directory: '.'
dependencies:
  files:
  - apps/mcp/src/guide.txt
  - apps/mcp/src/reply.rs
  - apps/mcp/src/server.rs
  - domain/workflows/workflow/skills/preload/main.yml
  - domain/workflows/workflow/skills/preload/subagent.yml
  directories:
  - apps/mcp/src/reply
reviewed:
  apps/mcp/src/guide.txt: 987b5c427e4ab889
  apps/mcp/src/reply: 89d2b2090be1e88b
  apps/mcp/src/reply.rs: e28780f6ac255e34
  apps/mcp/src/server.rs: addd45e8eba5450a
  domain/workflows/workflow/skills/preload/main.yml: d87a04cde8e9a386
  domain/workflows/workflow/skills/preload/subagent.yml: 345af2cdd99c04ad
---
# Can a new agent take the right next step?

## Outcome

Give a new agent a real request and the normal startup message. Can it choose the next tool, pass the right identifier and recognize success without help? Prioritize mistakes that change a run, hide evidence or send the agent to the wrong file.

The first session covered about 90 read-only MCP calls, CLI help and two UI endpoints. It did not exercise writes, live workflows, browser screens or the editor extension. Treat its workflow observations as predictions. The tables preserve that baseline for comparison.

## Acceptance

### Replay the decisions first

Record the build, connection mode, fixture, exact call, short reply and what the reader tried next. Mark a result **observed** for an actual call, **inferred** for a prediction from help or a schema, or **verified** when a fresh reader completes the action unaided. A clearer sentence alone is insufficient evidence.

| Request | Action to observe | Failure this catches |
| --- | --- | --- |
| Read the Code graph | Copy the graph name from `knowledge_graphs` into `knowledge_read`. Try the wrong case and recover using the suggestion. | The agent treats the ontology name as the graph. |
| Find the caller of `Toolbox.call` | Follow a resolved use to its source. Use the offered offset with `details=true` for possible matches. | The agent changes an unrelated method with the same name. |
| Explain a file’s rules | Read `arch_overview` with a path. Use `details=true` for global rules and `arch_check(exceptions=true)` to inspect allowed findings. | The agent misses a rule or confuses an exception with a failure. |
| Delegate a stage | Run one group through its last task. Then try parallel groups with one more writer than available checkouts and a reader. | An unnecessary reviewer starts, a fourth writer is sent too early, or the reader waits. |
| Resume a run | Recover the full request and stage list with `workflow_status(details=true)`. Open the published output by ID. | Truncation hides an instruction, or an earlier private result leaks into the next task. |

### Interpret the original observations

The startup message asks for `preload/main`. Record which optional guides the agent actually opens. In the repeated multi-project probe, tool descriptions led with their purpose. Search for `correction` returned one workflow whose excerpt repeated its name. Count distinct pairs of kind and ID before reporting duplicate results.

For a confusing result, compare the submitted text with the stored text and the rendered page. For an ambiguous word, record the incorrect action it caused. A public rename needs stronger evidence than a preference for a different label.

The tables below record the first observation and its proposed success criterion. They are a review backlog. Recheck each condition against the build under review.

### One word, one meaning

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Ask what "catalog" holds | The CLI `catalog` lists lint rules and languages. The `catalog_` tools hold skills, tasks and workflows. | One meaning, or two different words. |
| Ask what a "rule" is | A lint rule in `arch_rules`. A policy rule inside a graph in `knowledge_evaluate`. | The two never share a bare name in one reply. |
| Ask what a "note" is | An annotation on code, a comment on a graph and a document template named `note`. | Each has its own word. |
| Ask what "revision" means | A document hash, a source hash, a graph hash and a named graph snapshot. `knowledge_read` calls the snapshot `version`. | A hash and a named snapshot have different words everywhere. |
| Ask what "scope" means | A workflow, a task, an annotation range, a group's writable files and a scenario filter. | Each reply says which one it means. |
| Ask what "flow" means | A lint rule, a graph process and half of "workflow". | A reader can tell them apart from the name alone. |
| Ask what "overview" shows | Layers in `arch_overview`, chosen relationships in `knowledge_read` and check results on the `/overview` page. | One word per view. |
| Ask what "design" and "discovery" are | `design` is a workflow, a task group and a UI section. `discovery` is a workflow and stage 5 of `design`. | A stage never shares a name with a workflow. |

### One thing, one name

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Name the linter | arch, spec, architecture, checks, policy and linting all appear. | One name in tool names, help and documents. |
| Name the agent that reviews parallel groups | coordinator in `preload/main`, lead in `workflow_status`, main agent in `workflow_consolidate`. | One name. |
| Pass a run to a tool | `run` in workflow tools, `workflow_id` in documents and annotations. | One parameter name. |
| Read `[std]` beside a layer | The spec help calls it a level. The overview prints it with no label. | The reply names what the bracket is. |

### Instructions

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Find out who does the lead review | `preload/main` says start a subagent and do none of the work yourself. `workflow_status` says "Claim lead review yourself". | Both say the same. |
| Find the label for an uncertain match | Both preload skills say `possible`. Search prints `Candidate` and expand prints `Possible use`. | The skill and the reply use the same label. |
| Change the shared tool overview | It is stored twice, in `preload/main` and `preload/subagent`. Each reader sees one copy, so the cost is upkeep: the stale `possible` line is in both. | One source feeds both skills. |
| Count what must be read before a first action | `preload/main`, then `guide` (1,191 words), then `workflow/guide` (1,862 words), with overlap. | A newcomer reads one page for its own channel. |
| Read a `guide` paragraph as an agent | Browser clicks, CLI commands and MCP calls share one paragraph. | Each channel has its own section. |
| Follow a terse instruction | "Take the first match." "Hide the result and retry." Each needs context the reader lacks. | The sentence names what to match and what to retry. |
| Start a session | The server tells the agent to start the UI unless told otherwise. | The UI starts when someone will look at it. |

### Tool inputs

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Read any tool description | It opens with "exactly one of directory or assignment" before saying what the tool does. | The purpose comes first. |
| Choose parameters for `knowledge_read` | 14 parameters. `summary`, `overview`, `focus`, `query`, `depth` and `pins` combine into unnamed modes. | Each mode is named, with its own few parameters. |
| Read the `knowledge_save` schema | One call covers entities, claims, rules, citations, decisions, containers, overview and prerequisites. | A reader can find the two fields a simple claim needs. |
| Pass `code` after seeing `Code (code)` in the graph list | "Unknown graph code". The bracket is the ontology and is not labelled. | The error lists the graph names. The list labels the ontology. |
| Call `catalog_read` with `id="design"` and no kind | "supply kind with id". | The reply lists the kinds that have that ID. |
| Tell the read tool from the write tool | `knowledge_notes` reads, `knowledge_note` writes. | The names differ by a verb. |
| List things | `knowledge_graphs`, `docs_read` with no ID and `catalog_read` with no ID. | One pattern. |
| Ask `arch_rules` for spec syntax | Pass `"stopslop.spec"` or `"allow"` as if they were rule names. | Help topics are separate from rule names. |

### Replies about code

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Judge an intent search result | Every hit is `Candidate`, right or wrong, with no score. | Strong and weak hits look different. |
| Search for a behavior the project lacks | Eight confident-looking hits. | The reply says nothing matched well. |
| Expand a six-line method, `Toolbox.call` | About 75 lines. 27 are `Nearby` and 44 are `Possible use`, many matched only on the word "call". | The source and its resolved callers come first. The rest is opt-in. |
| Read the header `server.rs:56 (line 52)` | The second number is the first printed line. Nothing says so. | The header says "shown from line 52". |
| Read `code_impact` for one method | Files outside test folders are labelled `Test`. Whole test files are listed with no reason. | Each line says why it is affected. |
| Outline `.` at depth 2 | Folder names only. | Each folder shows a count or its purpose. |

### Replies about architecture

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| See the 39 excepted findings from `arch_check` | Only the count. The UI endpoint `/problems.json` lists them. | The agent can list them. |
| Learn what a "firm" finding is | Used in three tools and never defined. | Defined where first used. |
| Read `arch_dependencies` for `apps/mcp` | `116/0`, "row 0 at the bottom" and "Same-layer arrows cross separate instances" with no legend. | Each column and term is explained once in the reply. |
| Ask `arch_overview` about one file | 12 lines about the file, then about 90 lines of rules that apply everywhere. | The file's own rules first. Global rules on request. |
| Find the layer `apps/code` on disk | It is a layer name. No such directory exists. | A layer name cannot be mistaken for a path. |
| Read the gap summary | "imported, and by that name neither here nor in a manifest". | Plain wording such as "imports that resolve to nothing". |

### Replies about the graph

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Page through `knowledge_read` | Each page repeats the "Agent tools" entity with 48 tool names, and often the 50-route HTTP list. | A long property is shortened after its first appearance. |
| Read a focused entity | 64-character IDs for entities, relationships, links and verbs fill the reply. | Short handles. Full IDs on request. |
| Read `code/interfaces @ 3551` | A byte offset with no label. | Labelled, or replaced by a line number. |
| Read `Sense: 06008444-n` and "Grouped at depth 0 of 1 · Anything, Any verb, Anything" | Both assume the reader knows the word-sense dictionary. | One sentence says what a sense is and what depth does. |
| Look up the noun "reviewer" | A news commentator or a manuscript referee. Neither is a code reviewer. | The reply says when to leave a term unresolved. |
| Read the built-in `code` ontology | `Revision: new`. | It says built-in. |

### Replies about runs, guidance and documents

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Read `workflow_status` for a finished run | Two results, no stages. The request is cut off with "Full request in Runs", a UI page. | The agent can read the stages and the whole request. |
| Read stored output 1737 | ".NET 6 less manifest/package/project/known leaves said and line". | A person who did not do the work can follow it. |
| Compare IDs | Runs have 16 digits, outputs 4, assignments are strings. | A reader can tell which kind an ID is. |
| Rank guidance with `catalog_search` | Kind headings repeat inside the ranking. `correction` is printed twice. | One ranked list, each entry once. |
| List documents | 113 in one flat list with no type, staleness mark or starting point. | Grouped, with the first document to read marked. |
| Open `code/entry-points` | 78 linked files on one line before the title. | Links are collapsed or placed after the body. |
| Guess a document's subject from its title | "Why did this helper trigger two rules?" | The title names the subject. |
| Pick a template for one requirement | `use-case`, `objective` and `requirements` all sound right. | Each description says when to choose it over the others. |
| File this report | No template is for findings. `objective` was the nearest. | A review has a template, or the guide says where it belongs. |

### Empty results and errors

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Ask four tools for something absent | "No matching documents", "No annotations found", "No matching flows", "No matching rules". | One wording. |
| Ask for stale documents with 323 changed files | "No matching documents". It does not say how many were checked. | "113 checked, 0 stale". |
| Expand an unknown name | "`NoSuchThing.at_all` is nothing that is declared here". | Plain wording and a pointer to search. |
| Read a missing document | "Not found — document not found". | Said once, with the nearest IDs. |
| Evaluate a scenario on a graph with no rules | "No matching rules". The purpose of the tool stays unknown. | The reply says the graph has no rules to test. |

### One operation, three surfaces

| Check | First session | Proposed success criterion |
| --- | --- | --- |
| Find the MCP twin of a CLI command | `place`, `gaps`, `describe` and `catalog` fold into `arch_overview` and `arch_rules`. `search find`, `about`, `like`, `show` and `explore` become `code_search` and `code_expand`. | The same operation has the same name on each surface. |
| Look for graph or skill commands in `stopslop --help` | None are listed. | The help says where those live. |
| Read the help text | "Holds a codebase to its stopslop.spec, and shows it". "what it says of nothing". "14438 things declared". | Everyday wording. |

### Kept as it is

These read well on first contact: the rule list and per-rule help from `arch_rules`, a vocabulary from `ontology_read`, the stage listing of a workflow, exact-name `code_search`, `code_outline` on a file and the `use-case` template with its starter and example.
