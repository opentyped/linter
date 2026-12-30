---
template: goal
directory: '.'
---
# Goal

## Business case

A developer should be able to keep adding useful features for years without losing the ability to understand and change the system. Today a reviewer can explain the same API convention to three agents in three different sessions. Each patch fixes one endpoint. The next agent still makes the same mistake.

Stopslop turns what people learn while building software into project knowledge they can inspect and use again. A new agent should arrive knowing why the project exists, which promises matter, how the parts fit together and where to look for evidence. The owner should spend review time deciding whether the change is worth making.

## Essential now

Keep the current feature set. The owner describes the outcome and the limits. The Goal explains why the project exists. Each requirement describes one result a person can recognize. The knowledge graph connects requirements to decisions and code. Flows show how different inputs lead to different outcomes.

Developers can find code and callers across languages, enforce agreed architecture, attach feedback to source and review documents when code changes. Agents use skills and workflows to produce a reviewable diff with evidence. The same project is available from the terminal, editor, browser and MCP. A fresh checkout carries the decisions behind accepted changes.

## Exclusions

People decide what to build and approve the architecture. A finding alone never authorizes removing a feature. A correction starts a discussion. The owner must approve a proposed change to project guidance before it takes effect. Stopslop leaves agent execution to the host and language diagnostics to existing tools.

## Economics

Revenue I can imagine in future being specialized LLM provider, but most value comes from us actually using tool.

## Growth

Keep building Stopslop with Stopslop. The next priority is guiding agents and learning from corrections. When a mistake recurs, the agent proposes a reusable skill or rule with examples. The owner reviews the proposal. A fresh agent then tries a different feature. Did it follow the convention without a reminder? Did it leave legitimate exceptions alone?

Each new feature tests whether this approach scales. When a change repeatedly reaches unrelated code, fix the boundary before copying the pattern. Track which decisions still need explaining and which mistakes checks miss.

## Vision

A project can keep gaining useful features indefinitely. Stopslop becomes a shared database of programming knowledge and a set of tools that use it to guide design, implementation and review. An agent can suggest a feature, connect it to the Goal, explain what it touches and show how to remove it cleanly. The owner can confidently accept a good proposal without reconstructing the whole project first.

The ambition is to make that possible for any codebase. A model that learns domain concepts or one trained for a specific programming task could help. Try either only when we can measure whether it helps a fresh agent make a better decision.