// What this repository is held to. After a change: `linter lock`, and a word on why.
// Where a rule is wrong, the code says so: `linter:allow <rule> -- <why>`.

language "domain/parsing/languages/rust.toml"
language "domain/parsing/languages/typescript.toml"

rule "uses" "target/wasm32-wasip2/release/uses.wasm"
rule "flow" "target/wasm32-wasip2/release/flow.wasm"
rule "cohesive" "target/wasm32-wasip2/release/cohesive.wasm"
rule "inherit" "target/wasm32-wasip2/release/inherit.wasm"
rule "opens" "target/wasm32-wasip2/release/opens.wasm"
rule "versions" "target/wasm32-wasip2/release/versions.wasm"
rule "origins" "target/wasm32-wasip2/release/origins.wasm"
rule "owned" "target/wasm32-wasip2/release/owned.wasm"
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
rule "whole" "target/wasm32-wasip2/release/whole.wasm"
rule "slim" "target/wasm32-wasip2/release/slim.wasm"
rule "rest" "target/wasm32-wasip2/release/rest.wasm"

ignore "domain/indexing/crates/graph/tests/programs/*/**" \
    reason="repositories of their own: what languages are tested on"

rustfmt
clippy

files {
    only "*.toml" "*.lock" "*.nix" "arch" "goal.md" "README.md" "GUIDE.md" "action.yml" ".gitignore" ".github" \
        ".cargo" ".claude-plugin" "apps" "domain" "packages" "example"
}
owned

// What reaches out of the program, and the only places that do. Anything new starts without.
confine "std::process::Command" "std::os::*::process" \
    hint="a rule runs a program through sdk::Programs, and arch.spec says which" {
    to "domain/linting"
}
confine "cacache" hint="what is fetched is pinned" { to "domain/parsing/download" }
confine "ureq" hint="code is fetched in one place" { to "domain/parsing/download" }
confine "std::net" "axum" "tokio::net" hint="only the page has an address" { to "apps" }
confine "std::fs" hint="take the text, and leave reading to who gets it" { to "domain" }
confine "std::env" hint="take it as an argument" { to "domain/parsing" "domain/linting" "apps" }
confine "std::io::std*" hint="return it, and let an app print" { to "apps" }
deny "std::thread" hint="rayon has the threads"
confine "sqlite_vec" hint="embeddings belong to the index" { to "domain/indexing" }
confine "rusqlite" hint="only the index and project storage adapters access SQLite" {
    to "domain/indexing" "domain/linting/storage" "domain/workflows/storage"
}
confine "tree_sitter" hint="syntax is for `lang` to read" { to "domain/parsing" }
confine "wasmtime" "wasmtime_wasi" hint="only a runtime runs a module" { to "domain/parsing" "domain/linting" }

// Name resource actions by method. The local workflow and tool command endpoints use POST.
rest path="apps/linter/src/page/api/routes/**/*.rs" reply="Reply" {
    get "list" "read"
    post "create" "start" "mark" "apply" "call"
    put "put"
    patch "patch"
    delete "delete"
    request "Start" "Apply" "HashMap" "Value"
    response "Run" "Report" "Tool" "Object"
}
flow
untracked max=20
unused
resolved
cycles "files"
// The modules of a crate too, whatever files they use each other through.
cycles "modules" "domain/*/crates/*/src/*" "packages/*/src/*" "apps/*/src/*"
siblings max=2
// A type is read whole where it is declared: every impl of it is in its file, or in its trait's.
whole path="**/*.rs"
// Most functions of a package can be read at a glance.
slim lines=15 decisions=3 most=80 path="domain/*/crates/**/*.rs|packages/**/*.rs|apps/**/*.rs"
documented "domain/*/crates/*/src/lib.rs" "packages/*/src/lib.rs" "apps/*/src/main.rs" \
    "domain/linting/rules/*/*/lib.rs" "domain/parsing/packs/*/lib.rs" max=25 \
    hint="say what it is for, as who takes it would ask"
once length=12
free "struct|enum|union" path="**/*.rs"
free "class" path="**/*.ts"
factory "struct|enum|union" path="**/*.rs"
empty "struct|enum|union|class"
// No crate knows a language, a package manager or a tool: what is loaded does.
unsaid "npm" "npx" "pnpm" "yarn" "poetry" "Cargo" "Composer" "go.work" "Cargo.lock" "node_modules" "package.json" \
    "cargo" "Cargo.toml" "go.mod" "pip" "pyproject.toml" "pyvenv.cfg" "composer" "composer.json" "maven" "gradle" \
    "eslint" "prettier" "tsc" "clippy" "rustfmt" "PEP" "pubspec" "csproj" "NuGet" "tsconfig" "jsconfig" ".json" \
    "mix.exs" "build.sbt" "foundry.toml" "Rust" "Go" "Python" "Java" "PHP" "TypeScript" "JavaScript" "Elixir" "Scala" \
    "Solidity" "Dart" path="domain/*/crates/**/*.rs|domain/**/*.wit|packages/**/*.rs" \
    hint="say it in a language, a pack or a rule"
unsaid "fact" "facts" path="domain/**|apps/**|packages/**|**/*.md" hint="say what it is"
// What would fit anything says nothing of what it is.
vague "fact" "facts" "core" "util" "utils" "utility" "utilities" "helper" "helpers" "common" "shared" "misc" "stuff" \
    "thing" "things" "data" "info" "manager" "various" "general" "base" hint="name what it does, or what it is of"
unique "struct|enum|trait|union|class" {
    local "*Request" "*Response" path="apps/linter/src/page/api/routes/**/*.rs"
}
versions
inherit
opens
calls "*fs::read*.ok" "*.call_*.ok" "*.instantiate*.ok" hint="not there and not readable are two things"
origins "registry" "directory"
twins fields=4 members=5
nesting max=3
copies lines=8
agree hint="one runtime runs all modules" {
    in "Cargo.toml" "\nwasmtime = { version = \"{}\"" "\nwasmtime-wasi = { version = \"{}\""
}
agree hint="it is one plugin" {
    in "apps/mcp/plugin/plugin.json" "\"name\": \"{}\",\n  \"version\""
    in ".claude-plugin/marketplace.json" "\"name\": \"{}\",\n      \"source\""
    in "apps/mcp/plugin/hooks/start.sh" "skill {}:architecture"
}
agree hint="a release is all of them" {
    in "Cargo.toml" "[workspace.package]\nversion = \"{}\""
    in ".claude-plugin/marketplace.json" "\"version\": \"{}\""
    in "apps/mcp/plugin/plugin.json" "\"version\": \"{}\""
    in "apps/mcp/plugin/skills/architecture/SKILL.md" "opentyped/linter@v{}"
    in "GUIDE.md" "opentyped/linter@v{}" "tag = \"v{}\""
}

each "file" {
    name words=2 not="types|constants"
    lines max=400
}
each "file" path="**/*.rs" { name case="snake" }
each "file" path="**/src/**/*.ts*" { name case="kebab" }
// The front door of a crate says what is in it, and has nothing of its own.
each "file" name="lib" path="domain/*/crates/**" {
    has "function|struct|enum|trait|impl" max=0 hint="give it a file, and `pub use` it here"
}
each "function|method" {
    name words=3
    lines max=80
    params max=5
}
each "function|method" path="**/*.rs" {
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
deny "*Option::unwrap" "*Result::unwrap" "*Option::expect" "*Result::expect" "std::process::exit" \
    hint="answer an error"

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
    files { only "parsing" "indexing" "linting" "workflows" }
    tree {
        directory "*" {
            file "*.wit" case="snake" words=1
            directory "crates" required=#true {
                directory "*" case="snake" words=1 {
                    file "Cargo.toml" required=#true
                    file "build.rs"
                    // What it must do, and the concepts it is designed of: the architects requirements and blindesign.
                    file "requirements.md" "concepts.md"
                    directory "src" required=#true {
                        file "lib.rs" required=#true
                        file "*.rs" "*.sql" case="snake" words=1
                        // A directory holds the parts of one concept: two or more.
                        directory "*" case="snake" words=1 least=2 { file "*.rs" case="snake" words=1 }
                    }
                    directory "tests" { file "*.rs" case="snake" words=1 }
                }
            }
            directory "workflow" {
                file "*.yml" case="snake" words=2
                file "*" case="snake" words=1
                directory "*" case="snake" words=1 {
                    file "*" case="snake" words=1
                    directory "*" case="snake" words=1 { again }
                }
            }
            // What else a domain has is its own, and a layer inside it says what that is like.
            directory "*" case="snake" words=1 {
                file "Cargo.toml"
                file "*" case="snake" words=1
                directory "*" case="snake" words=1 { again }
            }
        }
    }

    layer "parsing" "parsing" {
        describe "gets code and manifests, and reads them: the same tree for every language"
        uses
        layer "download" "crates/download" {
            describe "fetches a file once, and keeps it by its SHA-256: the one place that asks the network"
        }
        layer "packs" "packs/*" {
            describe "one directory, one package manager, one WASM module"
            tree {
                file "Cargo.toml" "lib.rs" required=#true
                file "*.rs" case="snake" words=1
            }
            each "file" name="lib" {
                has "function" name="manifest|workspace|alias_file|fits" min=1 max=4 \
                    hint="register the reader functions with pack::guest!"
            }
            deny "sdk" hint="a pack is written with `pack`"
            deny "std::time" hint="a module is given what it needs"
            deny "std::collections::HashMap" "std::collections::HashSet" \
                hint="its order is not the same every time: take a BTree"
        }
    }
    layer "indexing" "indexing" {
        describe "keeps what was read, links it and finds it again: signatures, context, what uses what"
        uses "parsing"
    }
    layer "linting" "linting" {
        describe "holds what is indexed to arch.spec: rules, the catalog of them, and what they find"
        uses "parsing" "indexing"
        layer "storage" "crates/arch/Cargo.toml" "crates/arch/src/database.rs" {
            describe "stores the architecture lock and accepted flaws"
        }
        layer "rules" "rules" {
            describe "one directory, one rule, one WASM module"
            files { only "architecture" "code" "files" "tool" }
            owned
            each "file" name="lib" { has "function" name="check" min=1 max=1 }
            deny "pack" hint="a rule is written with `sdk`"
            deny "std::time" hint="a module is given what it needs"
            deny "std::collections::HashMap" "std::collections::HashSet" \
                hint="its order is not the same every time: take a BTree"
            layer "generic" "architecture/*" "code/*" "files/*" {
                describe "for any language: what may use what, what code is like, which files there are"
                tree {
                    file "Cargo.toml" "lib.rs" "example.txt" required=#true
                    file "*.rs" case="snake" words=1
                }
                calls "*.run" "*::run" hint="a rule that runs a program is a tool's"
            }
            layer "tool" "tool/*" {
                describe "what another tool says"
                tree {
                    file "Cargo.toml" "lib.rs" "example.txt" required=#true
                    file "*.rs" case="snake" words=1
                }
            }
        }
    }
    layer "workflows" "workflows" {
        describe "defines workflows, tasks and skills and guides agents through each run"
        uses "parsing" "indexing" "linting"
        layer "storage" "crates/workflow/Cargo.toml" "crates/workflow/src/database.rs" "crates/workflow/src/database" \
            "crates/workflow/src/schema.rs" "crates/workflow/src/schema.sql" {
            describe "stores project definitions and run snapshots"
        }
    }
}

layer "example" "example/*" {
    describe entrypoint "standalone examples built against the public SDK"
    uses "domain"
}

// One directory, one program: none knows another, and the next one is held to the same.
layer "apps" "apps/*" {
    describe entrypoint "what people and agents run"
    uses "packages" "domain"
    tree {
        file "Cargo.toml" required=#true
        file "build.rs"
        directory "src" required=#true {
            file "main.rs" required=#true
            directory "*" least=2 { any }
            any
        }
        directory "tests" required=#true { file "run.rs" required=#true; any }
        // What else a program has is its own, and a layer inside it says what that is like.
        directory "*" case="snake" words=1 { any }
    }
    layer "code" "src" "tests" "Cargo.toml" "build.rs" {
        describe "the program, which knows nothing of how its page is made"
        uses
    }
    layer "ui" "ui" {
        describe "the page, which knows nothing of how it is served"
        uses
        owned
        tsc
        eslint "src"
        prettier "src"
        // The server is asked in one place.
        confine "fetch" "XMLHttpRequest" "WebSocket" "EventSource" { to "model" }
        layer "model" "src/api" {
            describe "what is shown, and asking the server for it"
            uses
        }
        layer "theme" "src/theme.ts" {
            describe "global Emotion styles and map colors"
            uses "model"
        }
        layer "map" "src/pages/layers/_components/map" {
            describe "the map: the boxes files are in, where each is, and the drawing of them"
            uses "model" "theme"
        }
        layer "status" "src/_components/status.tsx" "src/_components/report.tsx" {
            describe "shared report types, loading and error states"
            uses "model" "status"
        }
        layer "markdown" "src/_components/markdown" {
            describe "edits Markdown and renders safe previews"
            uses
        }
        layer "store" "src/store" {
            describe "tracks data loading, errors and refreshes"
            uses "model" "status"
        }
        layer "navigation" "src/route.ts" {
            describe "reads browser routes and replaces the current selection"
            uses
        }
        layer "docs" "src/pages/docs" {
            describe "manages documentation, its templates and linked files"
            uses "model" "markdown" "store" "navigation"
        }
        layer "studio" "src/_components/studio" {
            describe "edits workflow definitions and tracks checklist progress"
            uses "model" "theme" "markdown"
        }
        layer "explorer" "src/pages/tools/_components/explorer" {
            describe "browses code selections, source and relationships"
            uses "model"
        }
        layer "actions" "src/pages/tools/_components/actions" {
            describe "shows architecture checks and workflow commands"
            uses "model" "status" "studio" "markdown"
        }
        layer "tools" "src/pages/tools/page.tsx" "src/pages/tools/styles.ts" {
            describe "routes the tool catalog to the appropriate workspace"
            uses "tools" "model" "status" "explorer" "actions" "docs"
        }
        layer "reports" "src/pages/overview" "src/pages/issues" "src/pages/rules" {
            describe "shows the project summary, findings and architecture rules"
            uses "model" "theme" "status"
        }
        layer "layers" "src/pages/layers/page.tsx" "src/pages/layers/_components/panel" {
            describe "controls map selection and displays layer details"
            uses "layers" "model" "theme" "map" "status" "navigation"
        }
        layer "catalog" "src/pages/skills" "src/pages/workflows" {
            describe "selects the editors available on each catalog page"
            uses "studio" "navigation"
        }
        layer "root" "src/root.tsx" "src/layout.tsx" "src/main.tsx" "*.ts" "*.js" {
            describe "assembles pages and routes in the application shell"
            uses "root" "model" "theme" "layers" "reports" "catalog" "status" "tools" "docs" "store" "navigation"
        }
    }
    // What an agent has of it: the Agent Plugins format, for any of them. What one wants its own way
    // is in .claude-plugin, where it looks for it.
    layer "plugin" "plugin" {
        describe "how an agent has it: the Agent Plugins format, for any of them"
        tree {
            file "plugin.json" "mcp.json" "install.sh" required=#true
            directory "bin" required=#true { file "linter" required=#true; file "*" }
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
