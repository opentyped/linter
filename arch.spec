// What this repository is held to. After a change: `linter lock`, and a word on why.
// Where a rule is wrong, the code says so: `linter:allow <rule> -- <why>`.

language "modules/languages/rust.toml"
language "modules/languages/typescript.toml"

model "modules/models/potion.toml"
architect "modules/architects/scope.yaml"
architect "modules/architects/layout.yaml"
architect "modules/architects/entities.yaml"
architect "modules/architects/domains.yaml"

rule "uses" "target/wasm32-wasip2/release/uses.wasm"
rule "flow" "target/wasm32-wasip2/release/flow.wasm"
rule "cohesive" "target/wasm32-wasip2/release/cohesive.wasm"
rule "entities" "target/wasm32-wasip2/release/entities.wasm"
rule "inherit" "target/wasm32-wasip2/release/inherit.wasm"
rule "opens" "target/wasm32-wasip2/release/opens.wasm"
rule "carries" "target/wasm32-wasip2/release/carries.wasm"
rule "versions" "target/wasm32-wasip2/release/versions.wasm"
rule "origins" "target/wasm32-wasip2/release/origins.wasm"
rule "owned" "target/wasm32-wasip2/release/owned.wasm"
rule "files" "target/wasm32-wasip2/release/files.wasm"
rule "deny" "target/wasm32-wasip2/release/deny.wasm"
rule "confine" "target/wasm32-wasip2/release/confine.wasm"
rule "external" "target/wasm32-wasip2/release/external.wasm"
rule "unused" "target/wasm32-wasip2/release/unused.wasm"
rule "cycles" "target/wasm32-wasip2/release/cycles.wasm"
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
rule "pair" "target/wasm32-wasip2/release/pair.wasm"
rule "agree" "target/wasm32-wasip2/release/agree.wasm"

rustfmt
clippy

tests "sdk/**/tests/**"
ignore "sdk/langs/lang/tests/*/**" reason="repositories of their own: what languages are tested on"

files { only "*.toml" "*.lock" "*.nix" "arch.spec" "arch.view" "goal.md" "README.md" "action.yml" ".gitignore" ".github" ".cargo" ".claude-plugin" "apps" "modules" "packages" "sdk" }
owned

layer "word" "packages/word" {
    describe std "names and globs, generic: compiled into every rule"
    uses
    external
    carries
}
layer "sdk" "sdk" {
    describe external "what loads modules and puts together what they say; no terminal, no exit"
    uses "word"
    owned
    // A domain, its crates, and the contract between two of them; the graph is one by itself.
    tree {
        directory "architect" "graph" "model" required=#true { any }
        directory "dsl" "langs" "packages" "rules" "workspace" required=#true {
            // What two of its crates agree on, and neither owns.
            file "*.wit" case="snake" words=1
            directory "*" case="snake" words=1 {
                file "Cargo.toml" required=#true
                directory "src" required=#true {
                    file "lib.rs" required=#true
                    file "*.rs" case="snake" words=1
                }
                directory "tests" { file "*.rs" case="snake" words=1 }
            }
        }
    }

    // What an arch.spec says. It knows nothing of code.
    layer "dsl" "dsl" {
        describe "arch.spec, read"
        uses
        files { only "config" "spec" }
        // A node of it, as a rule reads it: compiled into every rule.
        layer "config" "config" {
            describe "one node of it, as a rule gets it"
            uses
            external "serde" "serde_json"
            carries "serde" "serde_json"
        }
        layer "spec" "spec" {
            describe "all of it: modules, layers, checks"
            uses "config"
            external "anyhow" "globset" "kdl" "serde" "serde_json" "toml"
        }
    }

    // Reads the code of any language into one tree.
    layer "langs" "langs" {
        describe "reads code"
        uses
        files { only "kind" "lang" }
        // The words for what is in it: compiled into every rule.
        layer "kind" "kind" {
            describe "the words for what code is made of"
            uses
            external
            carries
        }
        layer "lang" "lang" {
            describe "grammars and queries, into the same tree for every language"
            uses "kind"
            external "anyhow" "serde" "toml" "tree_sitter"
        }
    }

    // Reads what a package says of itself, whoever manages it.
    layer "packs" "packages" {
        describe "reads manifests"
        uses
        files { only "package.wit" "sdk" "host" }
        layer "wit" "package.wit" {
            describe "what a pack is asked, and answers"
        }
        layer "sdk" "sdk" {
            describe "what a pack is written with: compiled into it, so it knows nothing else"
            uses
            external "anyhow" "jsonc_parser" "wit_bindgen"
            carries "anyhow" "jsonc_parser" "wit_bindgen"
        }
        layer "host" "host" {
            describe "runs packs"
            uses
            external "anyhow" "wasmtime" "wasmtime_wasi"
        }
    }

    // What both say, as one graph: what is declared, and what uses what.
    layer "graph" "graph" {
        describe "code and manifests together: what is declared and what uses what; search, outlines, clusters"
        uses "langs" "packs/host"
        files { require "Cargo.toml" "src/lib.rs"; only }
        external "anyhow" "globset" "leiden_rs" "rayon" "rust_stemmers" "thread_local"
        // What is not here is in arch.view until it is gone: add a thing, and not a helper.
        entities {
            Graph "everything there is: files, what they declare, and what that uses"
            File "one file of the project, in a language or in none"
            Reference "one place where something is used by its name"
            Spelled "a name in full, and how much of it is the path"
            Target "where a name leads: a file, several, a package from outside, or not known"
            Origin "what something is outside, when the project only passes it on"
            Paths "which files of a directory are read"

            Code "all files read, with what is declared and given in each"
            Scope "a place with names of its own: a file, a module, a type, a function"
            Site "a name where it is written, and what is expected there"
            Symbols "types as one thing each, however many files they are in"
            Declarations "all that is declared, to be looked up by its names"
            Ancestry "what a type extends, and what that does, as far as it is here"
            Namespace "the files that say they are in it, and those in one inside it"
            Index "where every name leads, as the index of a book"
            Found "what looking a name up came to: where it leads, and what it is when that is certain"
            Memory "what was looked up before, so that it is not again"
            Trail "where a search has been, so that it ends"
            Addresses "what code calls each file: by its module, its package, or the settings"
            Sight "what can be seen of the project from one place"
            Borders "which packages the code of a package sees"
            Alias "a name that stands for others, as a path of the project"
            Aliases "those that are looked through together"
            Pattern "a text with one star for any other"
            Fit "how a text is as a pattern says"
            Modules "the files of a language, by the module each is"
            Place "where a path leads: the files of a module, and what is left of the path"

            Package "what a manifest is of: a name, a directory, and what it needs"
            Packages "all of them: which a file is in, and which a name is of"
            Workspace "packages that are worked on together"
            Ecosystem "what reads the manifests of one language"
            Settings "what files as tsconfig.json say of the names below them"
            Setting "what one of those says, with what it takes from others"
            Folder "a directory on the disk, and which of its files are the project's"
            Scanner "what reads one file after another, one for each thread"
            Inherited "what a package has from the workspaces and packages above it"
            Neighbors "the packages beside one, and which of them it means"

            Uses "who uses what, asked of a graph"
            Link "two files, and how often one uses the other"
            Outline "code without what is inside of it"
            Search "finding what is called as some words are"
            Text "the words of one declaration, for a search by what it is about"
            Words "how telling each word is in a project"
            Cluster "declarations that use each other more than others"
            Clusters "a project taken apart into those"
        }
    }

    layer "architect" "architect" {
        describe "agents that judge an architecture, as files: what one is told, and in which order they work"
        uses
        files { require "Cargo.toml" "src/lib.rs"; only }
        external "anyhow" "globset" "serde" "serde_saphyr"
    }
    layer "model" "model" {
        describe "how alike texts are in what they mean, for search"
        uses
        files { require "Cargo.toml" "src/lib.rs"; only }
        external "anyhow" "model2vec_rs" "serde" "toml"
    }
    layer "rules" "rules" {
        describe "runs rules on the graph"
        uses "dsl" "langs/kind" "packs/host" "graph"
        files { only "rule.wit" "sdk" "host" }
        layer "wit" "rule.wit" {
            describe "what a rule is given, and answers"
        }
        layer "sdk" "sdk" {
            describe "what a rule is written with: compiled into it"
            uses
            external "serde_json" "wit_bindgen"
            carries "serde" "serde_json" "wit_bindgen"
            deny "spec" "graph" "packager" hint="it is compiled into every rule: `config` and `kind` are all it needs"
        }
        // The only one that knows what a rule may do.
        layer "host" "host" {
            describe "runs rules, and the programs a spec lets them run"
            uses
            external "anyhow" "rayon" "serde" "serde_json" "ts_rs" "wasmtime" "wasmtime_wasi"
        }
    }

    layer "workspace" "workspace" {
        describe "a repository under a spec, for any app"
        uses "rules/host" "dsl/spec" "langs/lang" "packs/host" "graph" "architect" "model"
        files { only "view" "catalog" "repo" }
        layer "view" "view" {
            describe "arch.view: the problems that are known, and what each layer used"
            uses
            external "anyhow" "kdl"
        }
        layer "catalog" "catalog" {
            describe "the rules and languages a release has"
            uses
            external "anyhow" "serde" "serde_json"
        }
        layer "repo" "repo" {
            describe "opens, checks and locks a repository"
            uses "view" "catalog"
            external "anyhow" "cacache" "git2" "ureq"
        }
    }
}

layer "modules" "modules" {
    describe domain "what is loaded at run time, and may come from anywhere"
    uses "sdk/rules/sdk" "sdk/packs/sdk" "word"
    files { only "architects" "languages" "models" "packs" "rules" "skills" }
    // What each says is the same every time, of what it is given.
    deny "std::time" hint="a module is given what it needs"
    deny "kit::bindings" "kit::run" "kit::Guest" "kit::Request" "kit::export" "pack::bindings" "pack::Guest" "pack::export" \
        hint="only the macro's"

    deny "std::collections::HashMap" "std::collections::HashSet" hint="its order is not the same every time: take a BTree"

    layer "languages" "languages" {
        describe "one file, one language"
        tree { file "*.toml" case="snake" words=1 }
    }
    layer "architects" "architects" {
        describe "one file, one agent that judges one thing"
        tree { file "*.yaml" case="snake" words=1 }
    }
    layer "skills" "skills" {
        describe "what architects should know: generic, or of one language"
        tree { file "*.md" case="snake" words=1 }
    }
    layer "models" "models" {
        describe "one file, one model to search with"
        tree { file "*.toml" case="snake" words=1 }
    }

    layer "packs" "packs/*" {
        describe "one directory, one package manager, one WASM module"
        uses
        tree {
            file "Cargo.toml" required=#true
            file "lib.rs" required=#true
            file "*.rs" case="snake" words=1
        }
        external "anyhow" "jsonc_parser" "nodejs_semver" "roxmltree" "saphyr" "semver" "toml"
        each "file" name="lib" { has "function" name="read|aliases" min=1 max=1 }
        deny "kit" hint="a pack is written with `pack`"
    }

    layer "rules" "rules" {
        describe "one directory, one rule, one WASM module"
        uses
        deny "pack" hint="a rule is written with `kit`"
        files { only "arch" "code" "repo" "language" }
        owned
        each "file" name="lib" { has "function" name="check" min=1 max=1 }

        layer "generic" "arch/*" "code/*" "repo/*" {
            describe "for any language: what may use what, what code is like, which files there are"
            uses
            tree {
                file "Cargo.toml" required=#true
                file "lib.rs" required=#true
                file "example.txt" required=#true
                file "*.rs" case="snake" words=1
            }
            external
            carries "serde" "serde_json" "wit_bindgen"
            calls "*.run" "*::run" hint="a rule that runs a program is of a language"
            deny "kit::programs::run" hint="a rule that runs a program is of a language"
        }
        layer "language" "language/*/*" {
            describe "what a tool of one language says"
            uses
            tree {
                file "Cargo.toml" required=#true
                file "lib.rs" required=#true
                file "example.txt" required=#true
                file "*.rs" case="snake" words=1
            }
            external "serde_json"
        }
    }
}

layer "apps" "apps" {
    describe entrypoint "what people and agents run"
    uses "sdk/workspace/repo" "sdk/workspace/catalog" "sdk/rules/host" "sdk/dsl/spec" "sdk/graph" "sdk/architect" "sdk/model"
    files { only "linter" "view" }
    layer "linter" "linter" {
        describe "the program: in the terminal, and for agents over MCP"
        uses
        files { require "Cargo.toml" "src/main.rs"; only "build.rs" "plugin" }
        external "anyhow" "clap" "serde" "serde_json"
        // What an agent has of it: the Agent Plugins format, for any of them. What one wants its own way
        // is in .claude-plugin, where it looks for it.
        layer "plugin" "plugin" {
            describe "how an agent has it: the Agent Plugins format, for any of them"
            tree {
                file "plugin.json" "mcp.json" "install.sh" required=#true
                directory "bin" required=#true { file "linter" required=#true }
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
    layer "view" "view" {
        describe "a page that shows files, what they use and what is wrong"
        uses
        files { require "Cargo.toml" "src/main.rs"; only "ui" "build.rs" }
        layer "code" "src" "Cargo.toml" "build.rs" {
            describe "the server, which knows no page"
            uses
            external "anyhow" "clap" "include_dir" "serde" "serde_json" "tiny_http" "ts_rs"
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
                external "d3-hierarchy"
            }
            layer "map" "src/map" {
                describe "files as a map"
                uses "model"
                external "react" "@deck.gl/*"
            }
            layer "panel" "src/panel" {
                describe "what is beside the map"
                uses "model"
                external "react" "@tanstack/*"
            }
            layer "root" "src/*.tsx" "*.ts" "*.js" {
                describe "puts the page together"
                uses "root" "model" "map" "panel"
                external "react" "react-dom" "vite" "@vitejs/*"
            }
        }
    }
}


// What reaches out of the program, and the only places that do. Anything new starts without.
confine "std::process::Command" "std::os::*::process" hint="a rule asks kit::Project, and arch.spec says what it may run" { to "sdk/rules/host" }
confine "ureq" "cacache" hint="what is fetched is pinned" { to "sdk/workspace/repo" }
confine "std::net" "tiny_http" hint="only the page has an address" { to "apps/view" }
confine "std::fs" hint="take the text, and leave reading to who knows the repository" { to "sdk/graph" "sdk/rules/sdk" "sdk/workspace/repo" }
confine "std::env" hint="take it as an argument" { to "sdk/workspace/repo" }
confine "std::io::std*" hint="return it, and let an app print" { to "apps" }
deny "std::thread" hint="rayon has the threads"
confine "tree_sitter" hint="syntax is for `lang` to read" { to "sdk/langs/lang" }
confine "wasmtime" "wasmtime_wasi" hint="only a runtime runs a module" { to "sdk/rules/host" "sdk/packs/host" }

flow
untracked max=20
unused
resolved "std::*"
cycles "files"
siblings max=2
once length=12
free "struct|enum|union" path="*.rs"
free "class" path="*.ts"
factory "struct|enum|union" path="*.rs"
empty "struct|enum|union|class"
// The sdk knows no language, no package manager and no tool: modules do.
unsaid "npm" "npx" "pnpm" "yarn" "poetry" "Cargo" "Composer" "go.work" "Cargo.lock" "node_modules" "package.json" "cargo" "Cargo.toml" "go.mod" "pip" "pyproject.toml" "pyvenv.cfg" \
    "composer" "composer.json" "maven" "gradle" "eslint" "prettier" "tsc" "clippy" "rustfmt" "PEP" \
    "pubspec" "csproj" "NuGet" "tsconfig" "jsconfig" ".json" "mix.exs" "build.sbt" "foundry.toml" \
    "Rust" "Go" "Python" "Java" "PHP" "TypeScript" "JavaScript" "Elixir" "Scala" "Solidity" "Dart" \
    path="sdk/*.rs|sdk/*.wit|packages/*.rs|apps/linter/*.rs" hint="say it in modules/"
// What would fit anything says nothing of what it is.
vague "facts" "core" "util" "utils" "utility" "utilities" "helper" "helpers" "common" "shared" \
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
pair "modules/languages/*.toml" "sdk/langs/lang/tests/*/arch.spec" hint="a program proves that it is read as the others are"

each "file" {
    name words=2 not="types|constants"
    lines max=400
}
each "file" path="*.rs" { name case="snake" }
each "file" path="*/src/*.ts*" { name case="kebab" }
// The front door of a crate says what is in it, and has nothing of its own.
each "file" name="lib" path="sdk/*" { has "function|struct|enum|trait|impl" max=0 hint="give it a file, and `pub use` it here" }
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
