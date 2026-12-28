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
Enable embeddings with `stopslop search init` to ask questions like “Where do we retry failed payments?”

Through MCP, agents can find code with `code_search`, scan signatures with `code_outline`,
and read selected functions with `code_expand`.

## Linting rules

The setup workflow writes your approved rules to `stopslop/stopslop.spec`.
For example, forbid the domain from importing the database client.
After reviewing the spec, lock it and check which imports break the rule.

```sh
stopslop lock --export
stopslop check
git add -f stopslop/stopslop.spec stopslop/stopslop.lock
```

Commit those two files for CI. Keep the project database local.

## Documents and annotations

Link a document to files or directories. Change the code and Stopslop flags the document for review.
To track a specific function, annotate its lines. Stopslop flags the note when those lines change.

## Skills, tasks and workflows

A **workflow** is a checklist for your agent. Each **task** includes a worked example,
a completion check and the **skills** needed to do it.

Connect the included `mcp` server to run setup, design and refactoring workflows.
Try `stopslop workflow start docs --mode plan` to review your docs before editing.

## UI

Select a layer to see what it uses and who depends on it. You can also inspect violations,
edit documents and follow workflow progress in your browser.

<p align="center">
  <img src=".github/assets/layers.png" alt="Layers preview for a sample bookstore, showing which packages use orders and which packages orders uses" width="100%">
</p>

## Get started

Run this in a Git repository on macOS or Linux with glibc. You need Git and curl.

```sh
curl -fsSL https://github.com/opentyped/stopslop/releases/latest/download/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
stopslop init
stopslop seed
stopslop ui
```

Open the printed URL and choose **New project** or **Existing project**.
The installer includes the CLI and the `mcp` server. Run it again to upgrade.

[Write your own rule](example/short/) · [Releases](https://github.com/opentyped/stopslop/releases)
