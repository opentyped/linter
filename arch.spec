// What this repository is held to. After a change: `linter lock`, and a word on why.
// Where a rule is wrong, the code says so: `linter:allow <rule> -- <why>`.

language "languages/rust.toml"
language "languages/typescript.toml"

rule "uses" "target/wasm32-wasip2/release/uses.wasm"
rule "owned" "target/wasm32-wasip2/release/owned.wasm"
rule "files" "target/wasm32-wasip2/release/files.wasm"
rule "deny" "target/wasm32-wasip2/release/deny.wasm"
rule "external" "target/wasm32-wasip2/release/external.wasm"
rule "unused" "target/wasm32-wasip2/release/unused.wasm"
rule "cycles" "target/wasm32-wasip2/release/cycles.wasm"
rule "each" "target/wasm32-wasip2/release/each.wasm"
rule "calls" "target/wasm32-wasip2/release/calls.wasm"
rule "once" "target/wasm32-wasip2/release/once.wasm"
rule "siblings" "target/wasm32-wasip2/release/siblings.wasm"
rule "twins" "target/wasm32-wasip2/release/twins.wasm"
rule "resolved" "target/wasm32-wasip2/release/resolved.wasm"
rule "clippy" "target/wasm32-wasip2/release/clippy.wasm" { run "cargo" }
rule "rustfmt" "target/wasm32-wasip2/release/rustfmt.wasm" { run "cargo" }
rule "eslint" "target/wasm32-wasip2/release/eslint.wasm" { run "npx" }
rule "prettier" "target/wasm32-wasip2/release/prettier.wasm" { run "npx" }
rule "tsc" "target/wasm32-wasip2/release/tsc.wasm" { run "npx" }
rule "untracked" "target/wasm32-wasip2/release/untracked.wasm"
rule "nesting" "target/wasm32-wasip2/release/nesting.wasm"

rustfmt
clippy

tests "*/*/tests/**"
ignore "rules/**/example/**" "sdk/repo/tests/languages/**" reason="repositories of their own: what rules and languages are tested on"

files { only "*.toml" "*.lock" "*.nix" "arch.spec" "arch.view" "goal.md" ".gitignore" ".cargo" ".claude" "apps" "languages" "packages" "rules" "sdk" }
owned

// Generic: nothing here knows what a spec is.
layer "packages" "packages/*" {
    uses
    cycles "instances"
    files { require "Cargo.toml" "src/lib.rs"; only }
    external "anyhow" "sha2" "ureq"
}

// What the host and a rule say to each other.
layer "contract" "sdk/contract" "sdk/wit" {
    uses
    external "serde" "serde_json"
}

// What a rule is written with. It is compiled into rules, so it knows nothing of the host.
layer "kit" "sdk/kit" {
    uses "contract"
    external "serde_json" "wit_bindgen"
    files { require "Cargo.toml" "src/lib.rs"; only }
    deny "std::fs*" "std::process*" "std::env*" "std::net*"
}

// What a spec says, and what code is. Neither knows the other, nor runs anything.
layer "model" "sdk/spec" "sdk/graph" {
    uses "contract" "packages"
    cycles "instances"
    files { require "Cargo.toml" "src/lib.rs"; only }
    external "anyhow" "globset" "kdl" "serde" "serde_json" "toml" "tree_sitter"
    deny "std::process*" "std::net*" "std::env*" "std::io::std*"
}

// Runs rules: the only one that knows what a module may do.
layer "host" "sdk/host" {
    uses "model" "contract"
    files { require "Cargo.toml" "src/lib.rs"; only }
    deny "std::net*" "std::env*" "std::io::std*"
    external "anyhow" "serde" "serde_json" "wasmtime" "wasmtime_wasi"
}

// What was seen of a repository.
layer "view" "sdk/view" {
    uses "host" "model"
    files { require "Cargo.toml" "src/lib.rs"; only }
    external "anyhow" "kdl"
    deny "std::process*" "std::net*" "std::env*" "std::io*" "std::fs*"
}

// All of it together, for any app.
layer "repo" "sdk/repo" {
    uses "view" "host" "model" "packages"
    deny "std::process*" "std::net*" "std::io::std*"
    external "anyhow" "git2" "wasmtime"
}

// One directory, one rule, one module; by what it is about.
layer "rules" "rules" {
    uses "kit" "packages"
    files { only "arch" "code" "repo" "language" }
    owned
    each "file" name="lib" { has "impl" min=1 }
    deny "std::fs*" "std::process*" "std::env*" "std::net*" hint="ask kit::Project"

    // Of any language, and so of no tool of one.
    layer "generic" "arch/*" "code/*" "repo/*" {
        uses
        files { require "Cargo.toml" "src/lib.rs"; only }
        external "serde"
        calls "*.run" "*.npm" hint="a rule that runs a program is of a language"
    }
    layer "language" "language/*/*" {
        uses
        files { require "Cargo.toml" "src/lib.rs"; only }
        external "serde_json"
    }
}

// What people and agents run.
layer "apps" "apps/*" {
    uses "repo" "host" "model"
    files { require "Cargo.toml" "src/main.rs"; only "ui" "build.rs" }
    layer "code" "src" "Cargo.toml" "build.rs" {
        uses
        external "anyhow" "clap" "include_dir" "serde" "serde_json" "tiny_http"
    }
    // What a page shows knows nothing of how it is shown.
    layer "page" "ui" {
        uses
        owned
        tsc
        eslint "src"
        prettier "src"
        layer "model" "src/model" { uses; external "d3-hierarchy" }
        layer "map" "src/map" { uses "model"; external "react" "@deck.gl/*" }
        layer "panel" "src/panel" { uses "model"; external "react" "@tanstack/*" }
        layer "root" "src/*.tsx" "*.ts" "*.js" { uses "root" "model" "map" "panel" }
    }
}

// One file, one language.
layer "languages" "languages" { files { only "*.toml" } }

untracked max=20
unused
resolved "std::*"
cycles "files"
siblings max=2
once length=12
twins fields=4 members=5
nesting max=3

each "file" {
    name words=2 not="util|utils|helper|helpers|common|shared|misc|types|constants"
    lines max=400
}
each "file" path="*.rs" { name case="snake" }
each "file" path="*/src/*.ts*" { name case="kebab" }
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
each "struct|enum|trait|type-alias" { name case="pascal" }

// Nothing may stop the program but `main`.
calls "*.unwrap" "*::unwrap" "*.expect" "*::expect" "panic!" "unreachable!" "todo!" "unimplemented!" "std::process::exit" hint="answer an error"
