// What this repository is held to. After a change: `stopslop lock`, and a word on why.
// Where a rule is wrong, the code says so: `stopslop:allow <rule> -- <why>`.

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
rule "markdown" "target/wasm32-wasip2/release/markdown.wasm"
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
rule "wrapper" "target/wasm32-wasip2/release/wrapper.wasm"
rule "single" "target/wasm32-wasip2/release/single.wasm"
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

ignore \
    "domain/indexing/crates/graph/tests/programs/*/**/*.{cs,dart,ex,go,java,js,json,kt,mod,php,py,rs,scala,sol,toml,ts,yaml}" \
    reason="repositories of their own: what languages are tested on"

ignore ".stopslop/documents/**/*.md" \
    reason="document templates limit the body separately from generated dependency hashes"

// Calls across process boundaries have no import for the index to resolve.
connect "apps/stopslop/ui/src/api/http.ts" "apps/stopslop/src/api.rs" via="http"
connect "apps/stopslop/vscode/src/cli.ts" "apps/stopslop/src/main.rs" via="cli"
connect "apps/mcp/src/ui.rs" "apps/stopslop/src/main.rs" via="cli"

rustfmt
clippy

markdown max=4096 { allow "README.md" "example/**/README.md" }

files {
    only "*.toml" "*.lock" "*.nix" ".stopslop" "README.md" "install.sh" "action.yml" ".gitignore" ".github" ".cargo" \
        "apps" "domain" "packages" "example" "schema.sql"
}
owned

// What reaches out of the program, and the only places that do. Anything new starts without.
confine "std::process::Command" "std::os::*::process" \
    hint="only rule runners, verified workflow commands and the Git adapter start programs" {
    to "domain/linting" "domain/workflows/verification" "packages/git"
}
confine "cacache" hint="what is fetched is pinned" { to "domain/parsing/download" }
confine "ureq" hint="code is fetched in one place" { to "domain/parsing/download" }
confine "std::net" "axum" "tokio::net" hint="only the local server listens on a socket" { to "apps" }
confine "std::fs" hint="keep filesystem access in the domain or its shared IO library" {
    to "domain" "packages/io" "packages/git"
}
confine "std::env" hint="take it as an argument" {
    to "domain/parsing" "domain/linting" "domain/workflows/verification" "apps"
}
confine "std::io::std*" hint="return it, and let an app print" { to "apps" }
deny "std::thread" hint="rayon has the threads"
confine "sqlite_vec" hint="embeddings belong to the index" { to "domain/indexing" }
confine "rusqlite" hint="only the index and project storage adapters access SQLite" {
    to "domain/indexing" "domain/workflows/storage"
}
confine "tree_sitter" hint="syntax is for `lang` to read" { to "domain/parsing" }
confine "wasmtime" "wasmtime_wasi" hint="only a runtime runs a module" { to "domain/parsing" "domain/linting" }

// Name resource actions by method. The local workflow and tool command endpoints use POST.
rest path="apps/stopslop/src/api/routes/**/*.rs" reply="Reply" {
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
// The extension host supplies these modules. Browser and Rust code cannot import them.
resolved "node:child_process" "node:crypto" "node:fs" "node:fs/promises" "node:os" "node:path" "node:util" "vscode"
confine "node:child_process" "node:crypto" "node:fs" "node:fs/promises" "node:os" "node:path" "node:util" "vscode" {
    to "apps/vscode"
}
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
single arguments=4
wrapper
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
    local "*Request" "*Response" path="apps/stopslop/src/api/routes/**/*.rs"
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
    in "apps/mcp/plugin/mcp.json" "\"mcpServers\": {\n    \"{}\": {"
}
agree hint="a release is all of them" {
    in "Cargo.toml" "[workspace.package]\nversion = \"{}\""
    in "apps/mcp/plugin/plugin.json" "\"version\": \"{}\""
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

layer "stopslop" ".stopslop" {
    describe std "versioned project knowledge, rules and module pins"
    files {
        only "*.spec" "*.lock" ".gitignore" "ontologies" "kg" "flows" "documents" "annotations" "skills" "tasks" \
            "workflows" "templates"
    }
}
layer "schema" "schema.sql" {
    describe domain "SQLite tables, indexes and triggers for the project database"
    uses
}
// Each explicit level places one group on the map. A nested check inherits its group.
layer "packages" "packages" {
    once length=12
    describe std "would mean the same in any project"
    uses
    layer "error" "error" {
        describe std "public errors and their classification"
        uses
    }
    layer "git" "git" {
        describe std "isolated worktrees, snapshots and diffs"
        uses
    }
    layer "hash" "hash" {
        describe std "SHA-256 digests and hex encoding"
        uses
    }
    layer "io" "io" {
        describe std "bounded file reads and stream writes"
        uses
    }
    layer "path" "path" {
        describe std "repository paths and glob matching"
        uses
    }
    layer "position" "position" {
        describe std "line numbers and byte offsets"
        uses
    }
    layer "text" "text" {
        describe std "identifier conventions and text matching"
        uses
    }
}

// Each uses what those before it made, and knows nothing of those after it. A crate is a directory of
// its domain: the next one is held to the same.
layer "domain" "domain" {
    once length=12
    describe domain "parsing, code search, design knowledge, architecture checks and workflows"
    uses "packages" "schema"
    files { only "parsing" "indexing" "knowledge" "linting" "workflows" }
    tree {
        directory "*" {
            file "*.wit" case="snake" words=1
            directory "crates" required=#true {
                directory "*" case="snake" words=1 {
                    file "Cargo.toml" required=#true
                    file "build.rs"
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
                directory "workflows" { file "*.yml" case="snake" words=2 }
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
        describe domain "parses source and package manifests into a common syntax tree"
        uses
        layer "download" "crates/download" {
            describe "fetches a file once, and keeps it by its SHA-256: project download client"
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
        describe domain "indexes symbols, resolves references and finds relevant code"
        uses "parsing"
    }
    layer "knowledge" "knowledge" {
        describe domain "connects documented requirements and proposed designs to flows and source declarations"
        uses "parsing" "indexing"
    }
    layer "linting" "linting" {
        describe domain "checks project files and dependencies against stopslop.spec"
        uses "parsing" "indexing"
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
        describe domain "defines workflows, tasks and skills and guides agents through each run"
        uses "parsing" "indexing" "knowledge" "linting"
        layer "verification" "crates/workflow/src/verify/checks.rs" {
            describe "runs build and test commands configured by the operator"
        }
        layer "storage" "crates/workflow/Cargo.toml" "crates/workflow/src/database.rs" "crates/workflow/src/database" {
            describe "stores disposable runs, assignments and references to verified outputs"
        }
    }
}

layer "example" "example/*" {
    once length=12
    describe entrypoint "standalone examples built against the public SDK"
    uses "domain"
}

// One directory, one program: none knows another, and the next one is held to the same.
layer "apps" "apps/*" {
    describe entrypoint "Stopslop CLI, management UI and MCP server"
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
        once length=12
        describe "command-line and server entry points"
        uses
        layer "cli" "cli" "cli.rs" {
            describe entrypoint "parses terminal input and renders results"
            uses
        }
        layer "http" "api" "api.rs" {
            describe entrypoint "serves the local HTTP API and web application"
            uses
        }
    }
    layer "vscode" "vscode" {
        once length=12
        describe entrypoint "editor notes, project feedback and diagnostics through the Stopslop CLI"
        uses
        owned
        tsc
        prettier "src" "tests"
        confine "node:child_process" { to "cli" }
        layer "model" "src/model.ts" {
            describe "note locations, revisions, text and agent handoff"
            uses
        }
        layer "cli" "src/cli.ts" {
            describe "run Stopslop and validate its JSON responses"
            uses "model"
        }
        layer "project" "src/project.ts" {
            describe "resolve workspace roots and keep each project's notes current"
            uses "model" "cli"
        }
        layer "editor" "src/check.ts" "src/inline.ts" "src/notes.ts" "src/picker.ts" "src/review.ts" "src/target.ts" {
            describe "capture selections, present feedback and review individual notes"
            uses "model" "project" "editor"
        }
        layer "extension" "src/extension.ts" {
            describe "register commands, listen for editor changes and refresh views"
            uses "model" "project" "editor"
        }
        layer "tests" "tests" {
            describe "verify extension behavior against a temporary project"
            uses "model" "cli" "extension"
        }
    }
    layer "ui" "ui" {
        once length=12
        describe "web interface for inspecting and maintaining a project"
        uses
        owned
        tsc
        eslint "src"
        prettier "src"
        confine "fetch" "XMLHttpRequest" "WebSocket" "EventSource" { to "api" }
        layer "api" "src/api" {
            describe entrypoint "generated client, HTTP requests and response types"
            uses
        }
        layer "navigation" "src/route.ts" {
            describe entrypoint "maps browser URLs to selections"
            uses
        }
        layer "theme" "src/theme.ts" {
            describe entrypoint "global styles, system typography and layer colors"
            uses "api"
        }
        layer "store" "src/store" {
            describe entrypoint "shared application state and refreshes"
            uses
        }
        layer "components" "src/_components" {
            describe entrypoint "reusable views shared across pages"
            uses "api" "store" "navigation"
            layer "loading" "loading.tsx" {
                describe "progress indicators and labels"
                uses
            }
            layer "status" "status.tsx" {
                describe "loading, failure and unavailable states"
                uses "loading"
            }
            layer "source" "source" {
                describe "code references, numbered excerpts and syntax highlighting"
                uses "loading" "status"
            }
            layer "design" "design" {
                describe "graph tabs, revision selection, diagram controls and node notes shared with flows"
                uses "status"
            }
            layer "report" "report.tsx" "finding.tsx" {
                describe "check summaries, issue previews and project setup prompts"
                uses "loading" "status" "source"
            }
            layer "markdown" "markdown" {
                describe "Markdown editor and preview"
                uses "loading"
            }
            layer "library" "library.tsx" {
                describe "shared document, annotation and template list and detail layout"
                uses
            }
            layer "path" "path" {
                describe "repository path inputs, validation and file browsing"
                uses "loading" "status"
            }
            layer "studio" "studio" {
                describe "skill and workflow editors and run history"
                uses "markdown" "loading"
            }
            layer "search" "search.tsx" {
                describe "ranked document and annotation results"
                uses "loading" "library" "studio"
            }
        }
        layer "pages" "src/pages" {
            describe entrypoint "routed screens and their private components"
            uses "api" "navigation" "theme" "components" "store"
            tree {
                directory "overview" "logs" "ontology" "design" "flows" "issues" "rules" "layers" "skills" "workflows" \
                    "docs" "annotations" "tools" {
                    file "page.tsx" required=#true
                    any
                }
            }
            layer "overview" "overview" {
                describe "recent activity and issues needing attention"
                uses
            }
            layer "ontology" "ontology" {
                describe "define the entity types, properties and relationships that graphs can use"
                uses
            }
            layer "design" "design" {
                describe "explore the entities, relationships and evidence in each named graph"
                uses
            }
            layer "flows" "flows" {
                describe "follow processes through graph nodes and inspect each simulated visit"
                uses
            }
            layer "logs" "logs" {
                describe "search activity with structured event fields and run links"
                uses
            }
            layer "issues" "issues" {
                describe "rule findings and their source locations"
                uses
            }
            layer "rules" "rules" {
                describe "architecture spec browser"
                uses
                layer "components" "_components" {
                    describe "rule details and filters"
                    uses
                }
                layer "view" "page.tsx" {
                    describe "selects rules and scopes"
                    uses "components"
                }
            }
            layer "layers" "layers" {
                describe "dependency map and selection details"
                uses
                layer "map" "_components/map" {
                    describe "calculates and draws the layer layout"
                    uses
                }
                layer "panel" "_components/panel" {
                    describe "details for selected files and layers"
                    uses "map"
                }
                layer "view" "page.tsx" {
                    describe "coordinates map and panel selection"
                    uses "map" "panel"
                }
            }
            layer "skills" "skills" {
                describe "skill library and editor"
                uses
            }
            layer "workflows" "workflows" {
                describe "task graph and workflow runs"
                uses
            }
            layer "annotations" "annotations" {
                describe "grouped notes on source ranges and their review"
                uses
            }
            layer "docs" "docs" {
                describe "documentation tabs, documents, dependencies and templates"
                uses "annotations"
                layer "model" "model.ts" {
                    describe "document drafts and validation"
                    uses
                }
                layer "styles" "styles.tsx" {
                    describe "document editor layout"
                    uses
                }
                layer "components" "_components" {
                    describe "document library, forms and file picker"
                    uses "model" "styles"
                }
                layer "view" "page.tsx" {
                    describe "coordinates document editing and template selection"
                    uses "model" "styles" "components"
                }
            }
            layer "tools" "tools" {
                describe "tool console with embedded document views"
                uses "docs/view" "annotations"
                layer "explorer" "_components/explorer" {
                    describe "search, source and references"
                    uses
                }
                layer "actions" "_components/actions" {
                    describe "tool inputs and results"
                    uses
                }
                layer "styles" "styles.ts" {
                    describe "tool tabs and workspace layout"
                    uses
                }
                layer "view" "page.tsx" {
                    describe "selects a workspace for the active tool"
                    uses "explorer" "actions" "styles"
                }
            }
        }
        layer "shell" "src/root.tsx" "src/layout.tsx" "src/main.tsx" {
            describe entrypoint "mounts the application and routes to pages"
            uses "shell" "api" "theme" "navigation" "components" "store" "pages"
        }
        layer "tests" "tests" {
            describe "browser and API contract tests"
            uses "api" "theme" "navigation" "components" "store" "pages" "shell"
        }
        layer "build" "*.ts" "*.js" "*.mjs" "*.json" "index.html" ".gitignore" ".prettierignore" {
            describe entrypoint "client generation, build and development configuration"
            uses "api"
        }
    }
    // What an agent has of it: the Agent Plugins format.
    layer "plugin" "plugin" {
        once length=12
        describe "agent plugin metadata, server command and guide packaging"
        tree {
            file "plugin.json" required=#true
            file "mcp.json" required=#true
            file "package.py" required=#true
        }
    }
}
