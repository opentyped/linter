<p align="center">
  <img src=".github/assets/stopslop.svg" alt="stopslop" width="360">
</p>

<p align="center">
  <a href="https://github.com/opentyped/stopslop/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/opentyped/stopslop/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/opentyped/stopslop/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/opentyped/stopslop?color=2563eb"></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-151b23?logo=rust">
  <img alt="macOS and Linux" src="https://img.shields.io/badge/macOS%20%7C%20Linux-151b23">
</p>

## What is it?

Your team agrees that the domain should never talk directly to the database.
Six months later, who remembers to check every import?

Stopslop checks that rule on your machine and in CI. When a dependency crosses a boundary,
it points to the exact line.

<p align="center">
  <img src=".github/assets/check.svg" alt="Stopslop catches a database import on line 1 of src/domain/order.ts" width="900">
</p>

## What else can I do?

- Explore dependencies on a map and spot cycles.
- Search code across 13 languages and see who calls a function before you change it.
- Link docs to files or packages and see which docs need a review after an edit.
- Give an AI agent a design or refactoring checklist and follow its progress.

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

For agent workflows, [connect the included MCP server](GUIDE.md#with-an-agent).

[User guide](GUIDE.md) · [Write your own rule](example/short/) · [Releases](https://github.com/opentyped/stopslop/releases)
