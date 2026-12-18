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

It brings the programs, tools to ask them, a skill, and a check before the agent says it is done. Then
ask for what you want: *"set up an architecture for this repository"*, *"domain code may not use the
database"*, *"why does `linter check` complain?"*

`apps/mcp/plugin` is an [Agent Plugin](https://agent-plugins.org): others that load those can have it
too. For one that only speaks MCP, install the programs as below and give it the command `mcp`.

## By hand

```sh
curl -fsSL https://github.com/opentyped/linter/releases/latest/download/install.sh | sh
```

Four programs, each by itself. `linter` holds code to its spec:

```sh
linter init                 # a spec for the languages that are here
linter check                # ends with 1 when something is not as it says
linter accept               # keep what is wrong today: later checks tell what is new
linter describe arch.spec   # how a spec is written; or any rule or language of `linter catalog`
linter add nesting          # have the spec name it
linter fmt                  # the spec in its one form: in order, with its comments
linter ui                   # files, what they use and what is wrong, as a page
```

`search` finds its way in code, and needs no spec:

```sh
search init                                   # the index in arch/, and a model of 64 MB: both can be left
search explore "how are payments retried"     # the code, how it hangs together, what uses it
search impact Wallet                          # what a change of it goes to
search affected src/wallet.ts                 # the files with tests that may break
```

`architect` says how to have agents of your own judge code and describe it, many at once, with the tools of `mcp`:

```sh
architect plan                                # which agents to start, in which order, and who writes the report
architect architect slop --subject src        # all one of them is told, to judge one directory
architect notes                               # what they found, where it is: `search show` tells it too
```

`mcp` has all of that as tools, for an agent of yours.

In GitHub Actions: `- uses: opentyped/linter@v0.1.3`

## A rule of your own

```rust
//! `short`: no function is longer than this.
//!
//! ```kdl
//! short max=20
//! ```

use sdk::{Setting, Kind, Project, Result};

fn check(setting: &Setting, project: &Project) -> Result {
    let max: u32 = setting.property("max")?;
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
