<p align="center">
  <img src=".github/assets/stopslop.svg" alt="stopslop" width="360">
</p>

<p align="center">
  <a href="https://github.com/opentyped/stopslop/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/opentyped/stopslop/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/opentyped/stopslop/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/opentyped/stopslop?color=2563eb"></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-151b23?logo=rust">
  <img alt="macOS and Linux" src="https://img.shields.io/badge/macOS%20%7C%20Linux-151b23">
</p>

Stopslop helps you and your AI agents explore a codebase, enforce architecture rules,
and follow the same workflow for every change.

- **Search code** across 13 languages. Search the index by name or enable embeddings to ask “Where do we retry failed payments?”
- **Trace dependencies** on a map. Spot cycles and see which callers a change could affect.
- **Check architecture** locally and in CI. Set rules for which layers can depend on each other and see the exact line that breaks a rule.
- **Run workflows** for project setup, design, and refactoring. Define tasks, attach skills, and track what your agent has finished.
- **Keep docs current** by linking them to files or packages. Stopslop flags them for review when the code changes.

<p align="center">
  <img src=".github/assets/check.svg" alt="Stopslop catches a database import on line 1 of src/domain/order.ts" width="900">
</p>

## Install

Stopslop installs the `linter` command on macOS and Linux (Intel and ARM).

```sh
curl -fsSL https://github.com/opentyped/stopslop/releases/latest/download/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
```

## Try it

Run these commands in your Git repository.

```sh
linter init
linter seed
linter ui
```

Open the printed URL, choose **New project** or **Existing project**, and follow the setup
questions. Once you approve the rules, run `linter check` whenever you change code.

To enable search with embeddings, run `linter search init` once. Then try
`linter search explore "Where do we retry failed payments?"`.

For agent workflows, [connect the included MCP server](GUIDE.md#with-an-agent).

[User guide](GUIDE.md) · [Write your own rule](example/short/) · [Releases](https://github.com/opentyped/stopslop/releases)
