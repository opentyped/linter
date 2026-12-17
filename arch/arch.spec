// What this repository is held to. After a change: `linter lock`, and a word on why.
// Where a rule is wrong, the code says so: `linter:allow <rule> -- <why>`.

language "domain/parsing/languages/rust.toml"
language "domain/parsing/languages/typescript.toml"

architect "domain/architects/agents/scope.yaml"
architect "domain/architects/agents/layout.yaml"
architect "domain/architects/agents/entities.yaml"
architect "domain/architects/agents/domains.yaml"

rule "uses" "target/wasm32-wasip2/release/uses.wasm"
rule "flow" "target/wasm32-wasip2/release/flow.wasm"
rule "cohesive" "target/wasm32-wasip2/release/cohesive.wasm"
rule "inherit" "target/wasm32-wasip2/release/inherit.wasm"
rule "opens" "target/wasm32-wasip2/release/opens.wasm"
rule "versions" "target/wasm32-wasip2/release/versions.wasm"
rule "origins" "target/wasm32-wasip2/release/origins.wasm"
rule "owned" "target/wasm32-wasip2/release/owned.wasm"
rule "pair" "target/wasm32-wasip2/release/pair.wasm"
rule "files" "target/wasm32-wasip2/release/files.wasm"
rule "deny" "target/wasm32-wasip2/release/deny.wasm"
rule "confine" "target/wasm32-wasip2/release/confine.wasm"
rule "unused" "target/wasm32-wasip2/release/unused.wasm"
rule "cycles" "target/wasm32-wasip2/release/cycles.wasm"
rule "documented" "target/wasm32-wasip2/release/documented.wasm"
rule "each" "target/wasm32-wasip2/release/each.wasm"
rule "free" "target/wasm32-wasip2/release/free.wasm"
rule "vague" "target/wasm32-wasip2/release/vague.wasm"
rule "unique" "target/wasm32-wasip2/release/unique.wasm"
rule "unsaid" "target/wasm32-wasip2/release/unsaid.wasm"
rule "factory" "target/wasm32-wasip2/release/factory.wasm"
rule "empty" "target/wasm32-wasip2/release/empty.wasm"
rule "calls" "target/wasm32-wasip2/release/calls.wasm"
rule "once" "target/wasm32-wasip2/release/once.wasm"
rule "tree" "target/wasm32-wasip2/release/tree.wasm"
rule "siblings" "target/wasm32-wasip2/release/siblings.wasm"
rule "twins" "target/wasm32-wasip2/release/twins.wasm"
rule "resolved" "target/wasm32-wasip2/release/resolved.wasm"
rule "clippy" "target/wasm32-wasip2/release/clippy.wasm" { run "cargo clippy" }
rule "rustfmt" "target/wasm32-wasip2/release/rustfmt.wasm" { run "cargo fmt" }
rule "eslint" "target/wasm32-wasip2/release/eslint.wasm" { run "node_modules/.bin/eslint" }
rule "prettier" "target/wasm32-wasip2/release/prettier.wasm" { run "node_modules/.bin/prettier" }
rule "tsc" "target/wasm32-wasip2/release/tsc.wasm" { run "node_modules/.bin/tsc" }
rule "untracked" "target/wasm32-wasip2/release/untracked.wasm"
rule "nesting" "target/wasm32-wasip2/release/nesting.wasm"
rule "copies" "target/wasm32-wasip2/release/copies.wasm"
rule "agree" "target/wasm32-wasip2/release/agree.wasm"

rustfmt
clippy

tests "domain/*/crates/*/tests/**" "apps/*/tests/**"
ignore "domain/parsing/crates/lang/tests/*/**" reason="repositories of their own: what languages are tested on"

files { only "*.toml" "*.lock" "*.nix" "arch" "goal.md" "README.md" "action.yml" ".gitignore" ".github" ".cargo" ".claude-plugin" "apps" "domain" "packages" }
owned

layer "arch" "arch" {
    describe std "this file, what it is locked to, and what was accepted"
    files { only "*.spec" "*.lock" "*.accepted" ".gitignore" }
}
layer "packages" "packages" {
    describe std "would mean the same in any project"
    uses
}

// Each uses what those before it made, and knows nothing of those after it. A crate is a directory of
// its domain: the next one is held to the same.
layer "domain" "domain" {
    describe domain "what this is about: code is read, kept and linked, held to rules, and judged"
    uses "packages"
    files { only "parsing" "indexing" "linting" "architects" }
    tree {
        directory "*" {
            file "*.wit" case="snake" words=1
            directory "languages" "models" { file "*.toml" case="snake" words=1 }
            directory "agents" { file "*.yaml" case="snake" words=1 }
            directory "skills" { file "*.md" case="snake" words=1 }
            // What is loaded when it runs, and may come from anywhere: one directory, one WASM module.
            directory "packs" "rules" { any }
            directory "crates" required=#true {
                directory "*" case="snake" words=1 {
                    file "Cargo.toml" required=#true
                    file "build.rs"
                    directory "src" required=#true {
                        file "lib.rs" required=#true
                        file "*.rs" "init.sql" case="snake" words=1
                        // One file, one thing that is kept: it, several of it, and in `db` how.
                        directory "models" { file "*.rs" case="snake" words=1 }
                    }
                    directory "tests" { file "*.rs" case="snake" words=1 }
                }
            }
        }
    }

    layer "parsing" "parsing" {
        describe "gets code and manifests, and reads them: the same tree for every language"
        uses
        layer "packs" "packs/*" {
            describe "one directory, one package manager, one WASM module"
            tree {
                file "Cargo.toml" "lib.rs" required=#true
                file "*.rs" case="snake" words=1
            }
            each "file" name="lib" { has "function" name="read|aliases" min=1 max=1 }
            deny "sdk" hint="a pack is written with `pack`"
            deny "std::time" hint="a module is given what it needs"
            deny "std::collections::HashMap" "std::collections::HashSet" hint="its order is not the same every time: take a BTree"
        }
    }
    layer "indexing" "indexing" {
        describe "keeps what was read, links it and finds it again: signatures, context, what uses what"
        uses "parsing"
    }
    layer "linting" "linting" {
        describe "holds what is indexed to arch.spec: rules, the catalog of them, and what they find"
        uses "parsing" "indexing"
        layer "rules" "rules" {
            describe "one directory, one rule, one WASM module"
            files { only "arch" "code" "repo" "language" }
            owned
            each "file" name="lib" { has "function" name="check" min=1 max=1 }
            deny "pack" hint="a rule is written with `sdk`"
            deny "std::time" hint="a module is given what it needs"
            deny "std::collections::HashMap" "std::collections::HashSet" hint="its order is not the same every time: take a BTree"
            layer "generic" "arch/*" "code/*" "repo/*" {
                describe "for any language: what may use what, what code is like, which files there are"
                tree {
                    file "Cargo.toml" "lib.rs" "example.txt" required=#true
                    file "*.rs" case="snake" words=1
                }
                calls "*.run" "*::run" hint="a rule that runs a program is of a language"
            }
            layer "language" "language/*/*" {
                describe "what a tool of one language says"
                tree {
                    file "Cargo.toml" "lib.rs" "example.txt" required=#true
                    file "*.rs" case="snake" words=1
                }
            }
        }
    }
    layer "architects" "architects" {
        describe "agents that describe a codebase, and judge whether it is as described"
        uses "parsing" "indexing" "linting"
    }
}

layer "apps" "apps" {
    describe entrypoint "what people and agents run"
    uses "packages" "domain"
    files { only "linter" "search" "architect" "mcp" }
    // Each is tried as it is run, on a repository of its own.
    pair "apps/*/src/main.rs" "apps/*/tests/run.rs" hint="run it, and look at what it says"
    layer "linter" "linter" {
        describe "the program that holds code to its spec, in the terminal and as a page"
        uses
        files { require "Cargo.toml" "src/main.rs"; only "build.rs" "plugin" "ui" "tests" }
        layer "code" "src" "tests" "Cargo.toml" "build.rs" {
            describe "the program, which knows nothing of how the page is made"
            uses
        }
        layer "page" "ui" {
            describe "the page, which knows nothing of how it is served"
            uses
            owned
            tsc
            eslint "src"
            prettier "src"
            // The server is asked in one place.
            confine "fetch" "XMLHttpRequest" "WebSocket" "EventSource" { to "model" }
            layer "model" "src/model" {
                describe "what is shown, and asking the server for it"
                uses
            }
            layer "map" "src/map" {
                describe "files as a map"
                uses "model"
            }
            layer "panel" "src/panel" {
                describe "what is beside the map"
                uses "model"
            }
            layer "root" "src/*.tsx" "*.ts" "*.js" {
                describe "puts the page together"
                uses "root" "model" "map" "panel"
            }
        }
        // What an agent has of it: the Agent Plugins format, for any of them. What one wants its own way
        // is in .claude-plugin, where it looks for it.
        layer "plugin" "plugin" {
            describe "how an agent has it: the Agent Plugins format, for any of them"
            tree {
                file "plugin.json" "mcp.json" "install.sh" required=#true
                directory "bin" required=#true { file "linter" "mcp" required=#true }
                directory "hooks" required=#true {
                    file "hooks.json" required=#true
                    file "*.sh" case="snake" words=1
                }
                directory "skills" required=#true {
                    directory "*" case="kebab" { file "SKILL.md" required=#true }
                }
            }
        }
    }
    layer "search" "search" {
        describe "the program that finds its way in code"
        uses
        files { require "Cargo.toml" "src/main.rs"; only "tests" }
    }
    layer "architect" "architect" {
        describe "the program that has agents judge and describe code, many at once"
        uses
        files { require "Cargo.toml" "src/main.rs"; only "tests" }
    }
    layer "mcp" "mcp" {
        describe "the program agents ask, with the tools of all domains"
        uses
        files { require "Cargo.toml" "src/main.rs"; only "tests" }
    }
}

// What reaches out of the program, and the only places that do. Anything new starts without.
confine "std::process::Command" "std::os::*::process" hint="a rule asks sdk::Project, and arch.spec says what it may run" { to "domain/linting" }
confine "cacache" hint="what is fetched is pinned" { to "domain/parsing" }
confine "ureq" hint="code is fetched in one place, and models are asked in one" { to "domain/parsing" "domain/architects" }
confine "std::net" "tiny_http" hint="only the page has an address" { to "apps/linter" }
confine "std::fs" hint="take the text, and leave reading to who gets it" { to "domain" }
confine "std::env" hint="take it as an argument" { to "domain/parsing" "domain/linting" "apps/architect" }
confine "std::io::std*" hint="return it, and let an app print" { to "apps" }
deny "std::thread" hint="rayon has the threads"
confine "rusqlite" "honker" "sqlite_vec" hint="one place knows how it is kept" { to "domain/indexing" }
confine "tree_sitter" hint="syntax is for `lang` to read" { to "domain/parsing" }
confine "wasmtime" "wasmtime_wasi" hint="only a runtime runs a module" { to "domain/parsing" "domain/linting" }

flow
untracked max=20
unused
resolved "std::*"
cycles "files"
siblings max=2
documented "domain/*/crates/*/src/lib.rs" "packages/*/src/lib.rs" "apps/*/src/main.rs" "domain/linting/rules/*/lib.rs" "domain/parsing/packs/*/lib.rs" max=25 hint="say what it is for, as who takes it would ask"
once length=12
free "struct|enum|union" path="*.rs" { except "domain/*/crates/*/src/models/*.rs" reason="`db` has what makes and keeps a model, as functions" }
free "class" path="*.ts"
factory "struct|enum|union" path="*.rs"
empty "struct|enum|union|class"
// No crate knows a language, a package manager or a tool: what is loaded does.
unsaid "npm" "npx" "pnpm" "yarn" "poetry" "Cargo" "Composer" "go.work" "Cargo.lock" "node_modules" "package.json" "cargo" "Cargo.toml" "go.mod" "pip" "pyproject.toml" "pyvenv.cfg" \
    "composer" "composer.json" "maven" "gradle" "eslint" "prettier" "tsc" "clippy" "rustfmt" "PEP" \
    "pubspec" "csproj" "NuGet" "tsconfig" "jsconfig" ".json" "mix.exs" "build.sbt" "foundry.toml" \
    "Rust" "Go" "Python" "Java" "PHP" "TypeScript" "JavaScript" "Elixir" "Scala" "Solidity" "Dart" \
    path="domain/*/crates/*.rs|domain/*.wit|packages/*.rs" hint="say it in a language, a pack or a rule"
unsaid "fact" "facts" path="domain/**|apps/**|packages/**|*.md" hint="say what it is"
// What would fit anything says nothing of what it is.
vague "fact" "facts" "core" "util" "utils" "utility" "utilities" "helper" "helpers" "common" "shared" \
    "misc" "stuff" "thing" "things" "data" "info" "manager" "various" "general" "base" \
    hint="name what it does, or what it is of"
unique "struct|enum|trait|union|class"
versions
inherit
opens
calls "*fs::read*.ok" "*.call_*.ok" "*.instantiate*.ok" hint="not there and not readable are two things"
origins "registry" "directory"
twins fields=4 members=5
nesting max=3
copies lines=8
agree hint="one runtime runs all modules" {
    in "Cargo.toml" "\nwasmtime = { version = \"{}\"" "\nwasmtime-wasi = \"{}\""
}
agree hint="it is one plugin" {
    in "apps/linter/plugin/plugin.json" "\"name\": \"{}\",\n  \"version\""
    in ".claude-plugin/marketplace.json" "\"name\": \"{}\",\n      \"source\""
    in "apps/linter/plugin/hooks/start.sh" "skill {}:architecture"
}
agree hint="a release is all of them" {
    in "Cargo.toml" "[workspace.package]\nversion = \"{}\""
    in ".claude-plugin/marketplace.json" "\"version\": \"{}\""
    in "apps/linter/plugin/plugin.json" "\"version\": \"{}\""
    in "apps/linter/plugin/skills/architecture/SKILL.md" "opentyped/linter@v{}"
    in "README.md" "opentyped/linter@v{}" "tag = \"v{}\""
}

each "file" {
    name words=2 not="types|constants"
    lines max=400
}
each "file" path="*.rs" { name case="snake" }
each "file" path="*/src/*.ts*" { name case="kebab" }
// The front door of a crate says what is in it, and has nothing of its own.
each "file" path="domain/*/crates/*/src/models/*.rs" { has "module" name="db" min=1 max=1 }
each "file" name="lib" path="domain/*/crates/*" { has "function|struct|enum|trait|impl" max=0 hint="give it a file, and `pub use` it here" }
each "function|method" {
    name words=3
    lines max=80
    params max=5
}
each "function|method" path="*.rs" {
    name case="snake"
    lines max=50
}
each "trait|interface" { has "method" max=10 }
each "struct" {
    name words=2
    has "field" max=9 hint="a type this wide is several: group what belongs together"
}
// Each type is one thing.
cohesive
each "struct|enum|class" { has "method" max=12 hint="what does this much is several: give each part a type of its own" }
each "struct|enum|trait|type-alias" { name case="pascal" }

// Clippy sees a call that stops the program. Passed on as a function, or named by an import, it
// does not.
deny "*Option::unwrap" "*Result::unwrap" "*Option::expect" "*Result::expect" "std::process::exit" hint="answer an error"
