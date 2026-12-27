# Linter

Catch architecture mistakes before they ship. Tell Linter which parts of your project can depend on each other, then run `linter check` locally or in CI.

For example, if your domain code imports the database directly, Linter shows you where the rule was broken.

```text
src/domain/order.ts:1: `domain` uses `db`: `../db/client.rows`
    `domain` may use no other layer
```

## Try it

Install on macOS or Linux, then run these commands in your Git repository.

```sh
curl -fsSL https://github.com/opentyped/linter/releases/download/v0.2.1/install.sh | LINTER_VERSION=v0.2.1 sh
export PATH="$HOME/.local/bin:$PATH"

linter init
linter seed
linter ui
```

Open the printed URL to set up your rules, explore dependencies, and review issues.

You can also search code across 13 languages, trace callers, and link docs to files so you know when they need a review.

For guided design and refactoring, [connect the included MCP server](GUIDE.md#with-an-agent).

[User guide](GUIDE.md) · [Write a rule](example/short/) · [Releases](https://github.com/opentyped/linter/releases)
