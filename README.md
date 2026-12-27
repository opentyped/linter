<p align="center">
  <img src=".github/assets/stopslop.svg" alt="stopslop" width="360">
</p>

<p align="center">
  <a href="https://github.com/opentyped/stopslop/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/opentyped/stopslop/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/opentyped/stopslop/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/opentyped/stopslop?color=2563eb"></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-151b23?logo=rust">
  <img alt="macOS and Linux" src="https://img.shields.io/badge/macOS%20%7C%20Linux-151b23">
</p>

Stopslop helps you and your AI agents understand a codebase and check that changes follow its architecture.

## Parsing, indexing and search

Stopslop builds an abstract syntax tree (AST) for each file it parses across 13 languages.
It indexes definitions and references so you can find a function and trace its callers.
Enable embeddings with `linter search init` to ask questions like “Where do we retry failed payments?”

Through MCP, agents can find code with `code_search`, scan signatures with `code_outline`,
and read selected functions with `code_expand`.

## Linting rules

If the domain must never import the database client, write that rule in `arch/arch.spec`.
Run `linter check` locally or in CI to see exactly which import broke it.

## Documents

Link a document to files or a package. Change the code and Stopslop flags the document for review.
For example, editing a payment handler can flag its retry policy for an update.

## Skills, tasks and workflows

A **workflow** is a checklist your agent follows. Each **task** defines what counts as done
and links to **skills** that explain how to do it.

<p align="center">
  <img src=".github/assets/workflow.svg" alt="Example refactor workflow. The old login route returns 404. The removal skill also requires the agent to check that existing users can still sign in." width="900">
</p>

Connect the included `mcp` server to your agent to run a setup, design or refactoring workflow.

## UI

Select a layer to see what it uses and who depends on it. You can also inspect violations,
edit documents and follow workflow progress in your browser.

<p align="center">
  <img src=".github/assets/layers.png" alt="Layers preview for a sample bookstore, showing which packages use orders and which packages orders uses" width="100%">
</p>

**Get started** on macOS or Linux from your Git repository.

```sh
curl -fsSL https://github.com/opentyped/stopslop/releases/latest/download/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
linter init
linter seed
linter ui
```

Open the printed URL and choose **New project** or **Existing project**.

[Write your own rule](example/short/) · [Releases](https://github.com/opentyped/stopslop/releases)
