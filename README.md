# linter

Holds a repository to an architecture that is written down. `arch.spec` says which layers there are,
what each may use and what its code looks like; the linter says where that is not so.

```kdl
layer "packages" "packages/*" { uses }
layer "apps" "apps/*" {
    uses "packages"
    each "function" { lines max=50 }
}
confine "std::process::Command" { to "apps" }
cycles "files"
```

Rust, TypeScript, JavaScript, Python, Go, Java, Kotlin, C#, PHP, Elixir, Solidity, Scala and Dart. Every
rule is a WASM module of its own, pinned by its SHA-256. A name it cannot be sure of is unknown, and
nothing is said of it.

## With an agent

This is all there is to install. In Claude Code:

```
/plugin marketplace add opentyped/linter
/plugin install arch@opentyped
```

In Codex:

```sh
codex plugin marketplace add opentyped/linter
codex plugin add arch@opentyped
```

It brings the program, tools to ask it, a skill, and a check before the agent says it is done. Then
ask for what you want: *"set up an architecture for this repository"*, *"domain code may not use the
database"*, *"why does `linter check` complain?"*

`apps/linter/plugin` is an [Agent Plugin](https://agent-plugins.org): others that load those can have it
too. For one that only speaks MCP, install the program as below and give it the command `linter mcp`.

## By hand

```sh
curl -fsSL https://github.com/opentyped/linter/releases/latest/download/install.sh | sh
linter init                 # a spec for the languages that are here
linter check                # ends with 1 when something is not as it says
linter view --accept        # keep what is wrong today: later checks tell what is new
linter catalog              # every rule and language
linter describe arch.spec   # how a spec is written; or any rule or language
linter add nesting          # have the spec name it
```

In GitHub Actions: `- uses: opentyped/linter@v0.1.3`

## A rule of your own

```rust
//! `short`: no function is longer than this.
//!
//! ```kdl
//! short max=20
//! ```

use sdk::{Config, Kind, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let max: u32 = config.prop("max")?;
    let mut found = Vec::new();
    for file in project.code() {
        let functions = file.declarations().into_iter().filter(|it| it.kind == Kind::Function);
        let long = functions.filter(|it| it.lines > max);
        found.extend(long.map(|it| file.finding(it.line, "is too long")));
    }
    Ok(found)
}

sdk::rule!(check);
```

A crate of type `cdylib`, with `sdk = { git = "https://github.com/opentyped/linter", tag = "v0.1.3" }`,
built for `wasm32-wasip2`. A spec names it by its path or URL: `rule "short" "rules/short.wasm"`.
What it starts with is what `linter describe short` says. [goal.md](goal.md) has the principles.
