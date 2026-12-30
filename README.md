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

The same setup enables local search by meaning across documents, annotations and workflows.

Through MCP, agents can find code with `code_search`, scan signatures with `code_outline`,
and read selected functions with `code_expand`.

## Linting rules

You can forbid the domain from importing the database client.
Setup writes your approved rules to `.stopslop/stopslop.spec` and locks the spec.
Finish the workflow and apply its changes before checking imports.
If you edit the spec later, run `stopslop lock` before checking again.

```sh
stopslop check
git add .stopslop
```

Commit `.stopslop/` to share rules, designs, documents, annotations and custom workflows.
Only `.stopslop/local/` is ignored. It holds the index, run history and temporary checkouts.

## Documents and annotations

Link a document to files or folders. Stopslop flags it for review when they change.
Use `stopslop docs read --stale` to list flagged documents and
`stopslop --json docs read ID` to get the revision and links.
On update, `stopslop docs save` removes any `--file` or `--folder` links you omit.

Leave a note on a function, file or folder. In the [VS Code extension](apps/stopslop/vscode/),
press **Alt+A** (**⌥A** on Mac) to pick a preset or write your own.

## Knowledge graph and flows

Ask your agent to run the `knowledge` workflow on your Goal. In **Design**, trace a
relationship to its source and code, leave notes or try a scenario in **Flows**.
Copy a graph to explore an alternative. Share graphs and revisions in `.stopslop/kg/`.

## Skills, tasks and workflows

Each **task** gives an agent instructions, **skills** and a result to deliver.
A **workflow** groups tasks into stages. Agents can work in parallel on separate Git
checkouts. Review each stage’s evidence and diff before applying the final changes.

Connect the included MCP server or try `stopslop workflow start docs --mode plan`.

## UI

Levels puts callers above their dependencies. Select a group to trace the source files behind each link.
Inspect violations, edit documents and follow workflow runs in your browser.

<p align="center">
  <img src=".github/assets/layers.png" alt="Layers preview for a sample bookstore, showing which packages use orders and which packages orders uses" width="100%">
</p>

## Get started

Run this in a Git repository on macOS or Linux with glibc. You need Git and curl.

```sh
curl -fsSL https://github.com/opentyped/stopslop/releases/latest/download/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
stopslop init
stopslop ui
```

Open the printed URL and choose **New project** or **Existing project**.
The installer includes the CLI and the `mcp` server. Run it again to upgrade.
Built-in workflows are available immediately. Delete a project override to restore its default.
The optional agent plugin runs `mcp --anywhere`. Put the installed server on your agent’s PATH.

[Write your own rule](example/short/) · [Releases](https://github.com/opentyped/stopslop/releases)
