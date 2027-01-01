//! What manifests say of one another is what their managers make of it.

use std::{
    fmt::Write as _,
    fs::{self, create_dir_all, remove_dir_all},
    path::Path,
};

use anyhow::{Context as _, Result};
use arch::{Arch, Linter};
use download::Cache;
use git2::Repository;
use host::{Finding, Trust};
use spec::DigestMap;

/// Languages, spec lines, files as `path: text`, and what is found.
type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], &'a [&'a str]);

const CASES: &[Case] = &[
    (
        "python",
        "resolved",
        &[
            (
                "pyproject.toml",
                r#"[project]
name = "store"
dependencies = ["httpx>=0.25", "my-lib", "PyYAML"]
"#,
            ),
            (
                "orders.py",
                "import httpx\nfrom httpx import Client\nimport my_lib.tools\nimport pathlib\nimport httpx_extra\nimport yaml\n",
            ),
        ],
        &["orders.py:5", "orders.py:6"],
    ),
    // Adding a sibling to a namespace must not change whether a missing import resolves.
    (
        "java kotlin",
        "resolved",
        &[
            ("single/Item.java", "package single; public class Item {}"),
            ("many/First.kt", "package many\nclass First"),
            ("many/Second.kt", "package many\nclass Second"),
            ("Client.java", "import single.Item;\nimport single.Missing;\nimport many.Missing;\nclass Client {}"),
            ("View.kt", "import many.First\nimport single.Missing\nimport many.Missing\nclass View"),
        ],
        &["Client.java:2", "Client.java:3", "View.kt:2", "View.kt:3"],
    ),
    // What npm and pnpm take is taken: a mark at the start, escapes in halves, a key twice, of
    // which the last counts, and a workspace file that says nothing.
    (
        "javascript",
        "origins \"registry\"",
        &[
            (
                "package.json",
                "\u{feff}{ \"name\": \"a\", \"description\": \"\\ud83d\\ude80\",\n\"dependencies\": {\n\"far\": \"1\",\n\"far\": \"owner/far\" } }",
            ),
            ("pnpm-workspace.yaml", "# nothing yet\n"),
            ("index.js", "export const one = 1;\n"),
        ],
        &["package.json:4"],
    ),
    (
        "php",
        "origins \"registry\"",
        &[
            (
                "composer.json",
                "{ \"description\": \"\\ud83d\\ude80\",\n\"repositories\": [\n{ \"type\": \"vcs\", \"url\": \"https://x.y/far\" }],\n\"require\": { \"a/far\": \"1\", \"a/far\": \"2\" } }",
            ),
            ("a.php", "<?php\nfunction one() { return 1; }\n"),
        ],
        &["composer.json:3"],
    ),
    // A nested member wins over a package of the same name outside the workspace.
    (
        "javascript",
        r#"layer "archive" "archive" { uses }
        layer "live" "live" { uses }
        layer "app" "app" { uses "archive" }"#,
        &[
            ("package.json", r#"{ "workspaces": ["app", "live"] }"#),
            ("archive/package.json", r#"{ "name": "shared" }"#),
            ("archive/index.js", "export const one = 1;\n"),
            ("live/package.json", r#"{ "workspaces": ["module"] }"#),
            ("live/module/package.json", r#"{ "name": "shared" }"#),
            ("live/module/index.js", "export const one = 2;\n"),
            ("app/package.json", r#"{ "dependencies": { "shared": "workspace:*" } }"#),
            ("app/index.js", "import { one } from \"shared\";\nexport const two = one;\n"),
        ],
        &["app/index.js:1", "app/package.json:1"],
    ),
    // Two languages of one family: one package each, not two of the same name.
    (
        "typescript javascript",
        r#"layer "a" "a" { uses }
        layer "b" "b" { uses }"#,
        &[
            ("a/package.json", r#"{ "name": "a", "main": "lib/start.ts" }"#),
            ("a/lib/start.ts", "export const one = 1;\n"),
            ("b/package.json", r#"{ "name": "b", "dependencies": { "a": "workspace:*" } }"#),
            ("b/index.ts", "import { one } from \"a\";\nexport const two = one;\n"),
        ],
        &["b/index.ts:1", "b/package.json:1"],
    ),
    // One that is called as what is needed is another, unless they are worked on together.
    (
        "javascript",
        r#"origins "registry" "directory"
        layer "ext" "ext" { uses }
        layer "tool" "tool" { uses }"#,
        &[
            ("ext/package.json", r#"{ "name": "typescript", "version": "10.0.0" }"#),
            ("ext/index.js", "export const one = 1;\n"),
            ("tool/package.json", r#"{ "devDependencies": { "typescript": "5.5.4" } }"#),
            ("tool/index.js", "import { one } from \"typescript\";\nexport const two = one;\n"),
        ],
        &[],
    ),
    // Together, one is taken when its version will do, and found where nothing says it is needed.
    (
        "javascript",
        r#"layer "a" "in/a" { uses }
        layer "b" "in/b" { uses }
        layer "c" "in/c" { uses }
        layer "d" "in/d" { uses }"#,
        &[
            ("package.json", r#"{ "workspaces": ["in/*"] }"#),
            ("in/a/package.json", r#"{ "name": "a", "version": "1.4.0" }"#),
            ("in/a/index.js", "export const one = 1;\n"),
            ("in/b/package.json", r#"{ "name": "b", "dependencies": { "a": "^1.2" } }"#),
            ("in/b/index.js", "export { one } from \"a\";\n"),
            ("in/c/package.json", r#"{ "name": "c", "dependencies": { "a": "^2" } }"#),
            ("in/c/index.js", "export { one } from \"a\";\n"),
            ("in/d/package.json", r#"{ "name": "d" }"#),
            ("in/d/index.js", "export { one } from \"a\";\n"),
        ],
        &["in/b/index.js:1", "in/b/package.json:1", "in/d/index.js:1"],
    ),
    // What a package offers is there only once it is built: which package it is of is certain.
    (
        "typescript",
        r#"layer "a" "in/a" { uses }
        layer "b" "in/b" { uses }"#,
        &[
            ("package.json", r#"{ "workspaces": ["in/*"] }"#),
            (
                "in/a/package.json",
                r#"{ "name": "@x/a", "exports": { ".": "./dist/index.js", "./*": { "types": "./dist/*.d.ts" } } }"#,
            ),
            ("in/a/src/one.ts", "export const one = 1;\n"),
            ("in/b/package.json", r#"{ "name": "b" }"#),
            ("in/b/index.ts", "export { one } from \"@x/a/one\";\n"),
            ("in/b/whole.ts", "export { two } from \"@x/a\";\n"),
        ],
        &["in/b/index.ts:1", "in/b/whole.ts:1"],
    ),
    // The file a directory is entered by, by its own name; not where a file is called as that is.
    (
        "typescript",
        r#"layer "a" "a" { uses }
        layer "b" "b" { uses }
        layer "c" "c.ts" { uses }"#,
        &[
            ("a/index.ts", "export const one = 1;\n"),
            ("c.ts", "export const one = 1;\n"),
            ("c/index.ts", "export const one = 1;\n"),
            ("b/one.ts", "export { one } from \"../a/index\";\n"),
            ("b/two.ts", "export { one } from \"../a/index.js\";\n"),
            ("b/not.ts", "export { one } from \"../c/index\";\n"),
        ],
        &["b/one.ts:1", "b/two.ts:1"],
    ),
    // Where Foundry is told to look, and from the project itself.
    (
        "solidity",
        r#"layer "token" "src/token" { uses }
        layer "vault" "src/vault" { uses }
        layer "other" "src/other" { uses }"#,
        &[
            ("foundry.toml", "[profile.default]\nsrc = 'src'\n"),
            ("remappings.txt", "@own/=src/\nlib/far:@far/=src/\n"),
            ("src/token/Token.sol", "contract Token {}\n"),
            (
                "src/vault/Vault.sol",
                "import {Token} from \"@own/token/Token.sol\";\ncontract Vault is Token {}\n",
            ),
            (
                "src/vault/Near.sol",
                "import {Token} from \"src/token/Token.sol\";\ncontract Near is Token {}\n",
            ),
            (
                "src/other/Far.sol",
                "import {Token} from \"@far/token/Token.sol\";\ncontract Far {}\n",
            ),
        ],
        &["src/vault/Near.sol:1", "src/vault/Vault.sol:1"],
    ),
    // What only says what is in another file is that one, where there is none.
    (
        "typescript javascript",
        r#"layer "types" "types" { uses }
        layer "code" "code" { uses }
        layer "page" "page" { uses }"#,
        &[
            ("tsconfig.json", r#"{ "compilerOptions": { "baseUrl": "." } }"#),
            ("types/index.d.ts", "export type One = string;\n"),
            ("code/two.js", "export const two = 1;\n"),
            ("code/two.d.ts", "export const two: number;\n"),
            ("page/one.ts", "import { One } from \"types\";\nexport const one: One = \"\";\n"),
            ("page/two.ts", "export { two } from \"../code/two\";\n"),
        ],
        &["page/one.ts:1", "page/two.ts:1"],
    ),
    // `exports` by a pattern, and nothing else the package has.
    (
        "typescript javascript",
        r#"layer "internal" "packages/ui/src/internal" { uses }
        layer "web" "apps/web" { uses }"#,
        &[
            (
                "apps/web/a.ts",
                r#"import {b} from "@stopslop/ui/button"; export const a=b;
"#,
            ),
            (
                "apps/web/package.json",
                r#"{"name":"web","dependencies":{"@stopslop/ui":"workspace:*"}}
"#,
            ),
            (
                "apps/web/tsconfig.json",
                r#"{"compilerOptions":{"noEmit":true,"module":"esnext","moduleResolution":"bundler"}}
"#,
            ),
            (
                "package.json",
                r#"{"name":"root","private":true,"workspaces":["apps/*","packages/*"]}
"#,
            ),
            (
                "packages/ui/package.json",
                r#"{"name":"@stopslop/ui","version":"1.0.0","exports":{"./*":"./src/internal/*.ts"}}
"#,
            ),
            ("packages/ui/src/internal/button.ts", "export const b=1;\n"),
        ],
        &["apps/web/a.ts:1"],
    ),
    // What is only called as that is not it.
    (
        "typescript javascript",
        r#"layer "internal" "packages/ui/button.ts" { uses }
        layer "web" "apps/web" { uses }"#,
        &[
            (
                "apps/web/a.ts",
                r#"import {b} from "@stopslop/ui/button"; export const a=b;
"#,
            ),
            (
                "apps/web/package.json",
                r#"{"name":"web","dependencies":{"@stopslop/ui":"workspace:*"}}
"#,
            ),
            (
                "apps/web/tsconfig.json",
                r#"{"compilerOptions":{"noEmit":true,"module":"esnext","moduleResolution":"bundler"}}
"#,
            ),
            (
                "package.json",
                r#"{"name":"root","private":true,"workspaces":["apps/*","packages/*"]}
"#,
            ),
            ("packages/ui/button.ts", "export const b=2;\n"),
            (
                "packages/ui/package.json",
                r#"{"name":"@stopslop/ui","version":"1.0.0","exports":{"./*":"./src/internal/*.ts"}}
"#,
            ),
            ("packages/ui/src/internal/button.ts", "export const b=1;\n"),
        ],
        &[],
    ),
    // By who asks: what says the types is what is in it.
    (
        "typescript javascript",
        r#"layer "lib" "packages/ui/lib" { uses }
        layer "old" "packages/ui/index.ts" { uses }
        layer "web" "apps/web" { uses }"#,
        &[
            (
                "apps/web/a.ts",
                r#"import {b} from "@stopslop/ui"; export const a=b;
"#,
            ),
            (
                "apps/web/package.json",
                r#"{"name":"web","dependencies":{"@stopslop/ui":"workspace:*"}}
"#,
            ),
            (
                "apps/web/tsconfig.json",
                r#"{"compilerOptions":{"noEmit":true,"module":"esnext","moduleResolution":"bundler"}}
"#,
            ),
            (
                "package.json",
                r#"{"name":"root","private":true,"workspaces":["apps/*","packages/*"]}
"#,
            ),
            ("packages/ui/index.ts", "export const b=1;\n"),
            ("packages/ui/lib/main.ts", "export const b=1;\n"),
            ("packages/ui/lib/types.ts", "export const b=1;\n"),
            (
                "packages/ui/package.json",
                r#"{"name":"@stopslop/ui","version":"1.0.0","exports":{".":{"types":"./lib/types.ts","default":"./lib/main.ts"}}}
"#,
            ),
            ("packages/ui/src/internal/button.ts", "export const b=1;\n"),
        ],
        &["apps/web/a.ts:1", "apps/web/package.json:1"],
    ),
    // Where an alias is meant, nothing is looked for below `baseUrl`.
    (
        "typescript javascript",
        r#"layer "ui" "src/ui" { uses }
        layer "db" "src/db" { uses }"#,
        &[
            (
                "package.json",
                r#"{ "name":"t", "private":true }
"#,
            ),
            ("src/db/q.ts", "export const q = 1;\n"),
            (
                "src/ui/a.ts",
                r#"import { q } from "db/q"; export const a = q;
"#,
            ),
            (
                "tsconfig.json",
                r#"{ "compilerOptions": { "noEmit":true,"module":"esnext","moduleResolution":"bundler","ignoreDeprecations":"5.0", "baseUrl": "src", "paths": { "db/*": ["../generated/*"] } } }
"#,
            ),
        ],
        &[],
    ),
    // A name is of what a project refers to, and what that does in turn: not of a project beside it
    // whose published package is used.
    (
        "csharp",
        r#"layer "db" "db" { uses }
        layer "shop" "shop" { uses "db" }
        layer "app" "app" { uses "shop" }
        layer "sample" "sample" { uses }"#,
        &[
            (
                "app/App.csproj",
                r#"<Project><ItemGroup><ProjectReference Include="..\shop\Shop.csproj" /></ItemGroup></Project>"#,
            ),
            ("app/App.cs", "using Db;\nnamespace App;\npublic class Main { Conn conn; }\n"),
            ("db/Db.csproj", "<Project></Project>"),
            ("db/Conn.cs", "namespace Db;\npublic class Conn {}\n"),
            (
                "sample/Sample.csproj",
                r#"<Project><ItemGroup><PackageReference Include="Db" Version="1.0" /></ItemGroup></Project>"#,
            ),
            ("sample/Main.cs", "using Db;\nnamespace Sample;\npublic class Main { Conn conn; }\n"),
            (
                "shop/Shop.csproj",
                r#"<Project><ItemGroup><ProjectReference Include="..\db\Db.csproj" /></ItemGroup></Project>"#,
            ),
            ("shop/Shop.cs", "using Db;\nnamespace Shop;\npublic class Shop { Conn conn; }\n"),
        ],
        &["app/App.cs:1"],
    ),
    // Of two aliases that say as much, the first is meant.
    (
        "typescript javascript",
        r#"layer "ui" "src/ui" { uses }
        layer "db" "src/db" { uses }"#,
        &[
            ("lib/db/q.ts", "export const q = 1;\n"),
            (
                "package.json",
                r#"{ "name":"t", "private":true }
"#,
            ),
            ("src/db/q.ts", "export const q = 1;\n"),
            (
                "src/ui/a.ts",
                r#"import { q } from "@/db/q.js"; export const a = q;
"#,
            ),
            (
                "tsconfig.json",
                r#"{ "compilerOptions": { "noEmit":true,"module":"esnext","moduleResolution":"bundler","ignoreDeprecations":"5.0", "paths": { "@/*": ["./src/*"], "@/*.js": ["./lib/*"] } } }
"#,
            ),
        ],
        &["src/ui/a.ts:1"],
    ),
    // From the directory of who takes another.
    (
        "typescript javascript",
        r#"layer "ui" "src/ui" { uses }
        layer "db" "src/db" { uses }"#,
        &[
            (
                "package.json",
                r#"{ "name":"t", "private":true }
"#,
            ),
            ("src/db/q.ts", "export const q = 1;\n"),
            (
                "src/ui/a.ts",
                r#"import { q } from "@/db/q"; export const a = q;
"#,
            ),
            (
                "tsconfig.json",
                r#"{ "compilerOptions": { "noEmit":true,"module":"esnext","moduleResolution":"bundler","ignoreDeprecations":"5.0", "paths": { "@/*": ["${configDir}/src/*"] } } }
"#,
            ),
        ],
        &["src/ui/a.ts:1"],
    ),
    // What is taken from a package of the workspace.
    (
        "typescript javascript",
        r#"layer "ui" "apps/web/ui" { uses }
        layer "db" "apps/web/db" { uses }"#,
        &[
            ("apps/web/db/q.ts", "export const q=1;\n"),
            (
                "apps/web/package.json",
                r#"{"name":"web","devDependencies":{"@stopslop/tsconfig":"workspace:*"}}
"#,
            ),
            (
                "apps/web/tsconfig.json",
                r#"{"extends":"@stopslop/tsconfig/base.json"}
"#,
            ),
            (
                "apps/web/ui/a.ts",
                r#"import {q} from "~/db/q"; export const a=q;
"#,
            ),
            (
                "package.json",
                r#"{"name":"root","private":true,"workspaces":["apps/*","packages/*"]}
"#,
            ),
            (
                "packages/tsconfig/base.json",
                r#"{"compilerOptions":{"noEmit":true,"module":"esnext","moduleResolution":"bundler","paths":{"~/*":["../../apps/web/*"]}}}
"#,
            ),
            (
                "packages/tsconfig/package.json",
                r#"{"name":"@stopslop/tsconfig","version":"1.0.0"}
"#,
            ),
        ],
        &["apps/web/ui/a.ts:1"],
    ),
    // Of several files that are referred to, the one that covers it.
    (
        "typescript javascript",
        r#"layer "ui" "src/ui" { uses }
        layer "db" "src/db" { uses }"#,
        &[
            (
                "package.json",
                r#"{ "name":"t", "private":true }
"#,
            ),
            ("src/db/q.ts", "export const q = 1;\n"),
            (
                "src/ui/a.ts",
                r#"import { q } from "@/db/q"; export const a = q;
"#,
            ),
            ("test/db/q.ts", "export const q=2;\n"),
            (
                "tsconfig.app.json",
                r#"{"include":["src"],"compilerOptions":{"noEmit":true,"module":"esnext","moduleResolution":"bundler","paths":{"@/*":["./src/*"]}}}
"#,
            ),
            (
                "tsconfig.json",
                r#"{"files":[],"references":[{"path":"./tsconfig.app.json"},{"path":"./tsconfig.test.json"}]}
"#,
            ),
            (
                "tsconfig.test.json",
                r#"{"include":["test"],"compilerOptions":{"noEmit":true,"module":"esnext","moduleResolution":"bundler","paths":{"@/*":["./test/*"]}}}
"#,
            ),
        ],
        &["src/ui/a.ts:1"],
    ),
    // Names only a package itself has.
    (
        "typescript javascript",
        r#"layer "ui" "src/ui" { uses }
        layer "db" "src/db" { uses }"#,
        &[
            (
                "package.json",
                r##"{"name":"t","imports":{"#db/*":"./src/db/*.ts"}}
"##,
            ),
            ("src/db/q.ts", "export const q = 1;\n"),
            (
                "src/ui/a.ts",
                r##"import {q} from "#db/q"; export const a=q;
"##,
            ),
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noEmit":true,"module":"esnext","moduleResolution":"bundler"}}
"#,
            ),
        ],
        &["src/ui/a.ts:1"],
    ),
    // All of a namespace that is in several files: only where each of them is in another layer is it
    // certain. Java and Kotlin have the same ones.
    (
        "java kotlin",
        r#"layer "db" "src/db" { uses }
        layer "split" "src/split" { uses }
        layer "near" "src/near" { uses }
        layer "page" "src/page" { uses }"#,
        &[
            ("src/db/One.java", "package a.db;\npublic class One {}\n"),
            ("src/db/Two.kt", "package a.db\n\nclass Two\n"),
            ("src/split/Three.java", "package a.split;\npublic class Three {}\n"),
            ("src/page/Four.kt", "package a.split\n\nclass Four\n"),
            ("src/near/Near.java", "package a.near;\nimport a.db.Two;\npublic class Near {}\n"),
            (
                "src/page/Page.kt",
                "package a.page\n\nimport a.db.*\nimport a.split.*\n\nclass Page\n",
            ),
        ],
        &["src/near/Near.java:2", "src/page/Page.kt:3"],
    ),
    // What the grammar of Kotlin takes for an expression, below an annotation.
    (
        "kotlin",
        r#"layer "marks" "marks" { uses }
        layer "page" "page" { uses }"#,
        &[
            ("marks/Mark.kt", "package a.marks\n\n@Retention\nannotation class Mark\n"),
            ("marks/Size.kt", "package a.marks\n\n@Mark\nconst val SIZE = 1\n"),
            ("page/One.kt", "package a.page\n\nimport a.marks.Mark\n"),
            ("page/Two.kt", "package a.page\n\nimport a.marks.SIZE\n\nval kind = One::class\n"),
        ],
        &["page/One.kt:3", "page/Two.kt:3"],
    ),
    // A namespace has what those around it have, and a project what one of its files imports for all:
    // another project does not. A type in two files is in both.
    (
        "csharp",
        r#"layer "clock" "clock" { uses }
        layer "db" "db" { uses }
        layer "web" "web" { uses }
        layer "far" "far" { uses }"#,
        &[
            ("db/Db.csproj", "<Project />"),
            ("clock/Clock.cs", "namespace Shop;\npublic class Clock {}\n"),
            (
                "db/Conn.cs",
                "namespace Shop.Db;\npublic partial class Conn {}\npublic class Row {}\n",
            ),
            ("db/More.cs", "namespace Shop.Db;\npublic partial class Conn {}\n"),
            (
                "web/Web.csproj",
                "<Project>\n<ProjectReference Include=\"..\\db\\Db.csproj\" /></Project>",
            ),
            ("web/All.cs", "global using Shop.Db;\nglobal using Line = Shop.Db.Row;\n"),
            ("web/Near.cs", "namespace Shop.Web\n{\n    class Near { Clock clock; }\n}\n"),
            (
                "web/Own.cs",
                "namespace Shop.Web\n{\n    class Row {}\n    class Own { Row row; }\n}\n",
            ),
            ("web/Part.cs", "namespace Shop.Web;\nclass Part { Conn conn; }\n"),
            ("web/Short.cs", "namespace Shop.Web;\nclass Short { Line line; }\n"),
            ("far/Far.csproj", "<Project />"),
            ("far/Not.cs", "namespace Far;\nclass Not { Conn conn; Line line; Clock clock; }\n"),
        ],
        &["web/All.cs:1", "web/Near.cs:3", "web/Part.cs:2", "web/Short.cs:2", "web/Web.csproj:2"],
    ),
    // Names for files of the project: taken from another file, found below `baseUrl`, said by those
    // a file refers to. Not those of a file nearer, nor where two do not agree.
    (
        "typescript javascript",
        r#"layer "ui" "app/ui" { uses }
        layer "page" "app/page" { uses }
        layer "near" "app/near" { uses }
        layer "split" "split/main" { uses }
        layer "parts" "split/parts" { uses }"#,
        &[
            (
                "tsconfig.base.json",
                "{ // for all\n\"compilerOptions\": { \"paths\": { \"@/*\": [\"./gone/*\", \"./app/*\"], } } }",
            ),
            (
                "app/tsconfig.json",
                r#"{ "extends": "../tsconfig.base", "compilerOptions": { "strict": true } }"#,
            ),
            ("app/ui/button.tsx", "export const button = 1;\n"),
            (
                "app/page/index.ts",
                "import { button } from \"@/ui/button\";\nimport { far } from \"@/ui/none\";\nexport const b = button + far;\n",
            ),
            ("app/near/jsconfig.json", r#"{ "compilerOptions": { "baseUrl": ".." } }"#),
            (
                "app/near/index.js",
                "import { button } from \"@/ui/button\";\nimport { button as two } from \"ui/button\";\nexport const b = button + two;\n",
            ),
            (
                "split/tsconfig.json",
                r#"{ "files": [], "references": [{ "path": "./one.json" }, { "path": "./two.json" }] }"#,
            ),
            (
                "split/one.json",
                r##"{ "compilerOptions": { "paths": { "~/*": ["./parts/*"], "#/*": ["./parts/*"] } } }"##,
            ),
            (
                "split/two.json",
                r##"{ "compilerOptions": { "paths": { "~/*": ["./parts/*"], "#/*": ["./main/*"] } } }"##,
            ),
            ("split/parts/a.ts", "export const a = 1;\n"),
            ("split/main/a.ts", "export const a = 1;\n"),
            (
                "split/main/index.ts",
                "import { a } from \"~/a\";\nimport { a as b } from \"#/a\";\nexport const c = a + b;\n",
            ),
        ],
        &["app/near/index.js:2", "app/page/index.ts:1", "split/main/index.ts:1"],
    ),
    (
        "java php",
        r#"origins "registry""#,
        &[
            (
                "pom.xml",
                "<project><groupId>g</groupId><artifactId>all</artifactId><version>1</version><modules><module>a</module><module>b</module></modules></project>",
            ),
            (
                "a/pom.xml",
                "<project><parent><groupId>g</groupId><artifactId>all</artifactId><version>1</version></parent><artifactId>a</artifactId></project>",
            ),
            (
                "b/pom.xml",
                "<project><parent><groupId>g</groupId><artifactId>all</artifactId><version>1</version></parent><artifactId>b</artifactId><dependencies>\n<dependency><groupId>g</groupId><artifactId>a</artifactId><version>1</version></dependency>\n<dependency><groupId>g</groupId><artifactId>far</artifactId><version>1</version></dependency></dependencies></project>",
            ),
            (
                "far/pom.xml",
                "<project><groupId>g</groupId><artifactId>far</artifactId><version>1</version></project>",
            ),
            (
                "h/composer.json",
                "{ \"repositories\": [{ \"type\": \"path\", \"url\": \"in/*\" }], \"require\": {\n\"v/a\": \"^1\",\n\"v/b\": \"^1\" } }",
            ),
            ("h/in/a/composer.json", r#"{ "name": "v/a" }"#),
            ("b/composer.json", r#"{ "name": "v/b" }"#),
        ],
        &["b/pom.xml:2", "h/composer.json:2"],
    ),
    // pnpm links what `workspace:` says; the rest only if told to, which is not said here.
    (
        "javascript",
        r#"origins "registry"
        versions"#,
        &[
            (
                "pnpm-workspace.yaml",
                "packages:\n  - in/*\n  - '!in/no'\ncatalog:\n  react: ^18\ncatalogs:\n  next:\n    react: ^19\n  far:\n    lost: owner/lost\noverrides:\n  'over@1': owner/over\n",
            ),
            ("in/a/package.json", r#"{ "name": "a", "version": "1.0.0" }"#),
            ("in/no/package.json", r#"{ "name": "no", "version": "1.0.0" }"#),
            (
                "in/b/package.json",
                "{ \"name\": \"b\", \"dependencies\": {\n\"a\": \"workspace:*\",\n\"no\": \"^1\",\n\"over\": \"^1\",\n\"react\": \"catalog:\",\n\"lost\": \"catalog:far\" } }",
            ),
            (
                "in/c/package.json",
                "{ \"name\": \"c\", \"dependencies\": {\n\"a\": \"^1\",\n\"react\": \"catalog:next\" } }",
            ),
            (
                "in/d/package.json",
                "{ \"name\": \"d\", \"dependencies\": {\n\"react\": \"catalog:none\" } }",
            ),
        ],
        &[
            "in/b/package.json:2",
            "in/b/package.json:6",
            "in/c/package.json:3",
            "in/d/package.json:2",
            "pnpm-workspace.yaml:12",
        ],
    ),
    // `go.work` has modules used from here whatever their version, and says of which others.
    (
        "go",
        r#"origins "registry"
        layer "a" "a" { uses }
        layer "b" "b" { uses }
        layer "c" "c" { uses }"#,
        &[
            ("go.work", "go 1.24\nuse (\n\t./a\n\t./b\n)\nreplace x.y/far => ./c\n"),
            ("a/go.mod", "module x.y/a\n"),
            ("a/a.go", "package a\n\nfunc One() {}\n"),
            ("b/go.mod", "module x.y/b\nrequire x.y/a v9.9.9\nrequire x.y/far v1.0.0\n"),
            ("b/b.go", "package b\n\nimport \"x.y/a\"\n\nfunc two() { a.One() }\n"),
            ("c/go.mod", "module x.y/far\nrequire x.y/a v1.0.0\n"),
        ],
        &["b/b.go:3", "b/go.mod:2", "b/go.mod:2", "b/go.mod:3", "b/go.mod:3", "go.work:6"],
    ),
    // The files of one directory are one module, and use each other as they like; directories do not.
    (
        "go",
        r#"cycles "files""#,
        &[
            ("go.mod", "module x.y/a\n"),
            ("one.go", "package a\n\nfunc One() { Two() }\n"),
            ("two.go", "package a\n\nfunc Two() { One() }\n"),
            ("in/in.go", "package in\n\nimport \"x.y/a/out\"\n\nfunc In() { out.Out() }\n"),
            ("out/out.go", "package out\n\nimport \"x.y/a/in\"\n\nfunc Out() { in.In() }\n"),
        ],
        &["in:0", "out:0"],
    ),
    // What the root takes instead is for its members too, where its version will do.
    (
        "rust javascript python",
        r#"origins "registry"
        layer "high" "high" { uses }
        layer "low" "low" { uses }
        layer "old" "old" { uses }"#,
        &[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"low\"]\n[patch.crates-io]\nlog = { path = \"high\" }\n",
            ),
            ("high/Cargo.toml", "[package]\nname = \"log\"\nversion = \"1.2.0\"\n"),
            ("high/src/lib.rs", "pub fn go() {}\n"),
            ("low/Cargo.toml", "[package]\nname = \"low\"\n[dependencies]\nlog = \"1\"\n"),
            ("low/src/lib.rs", "pub fn go() {\n    log::go();\n}\n"),
            ("old/Cargo.toml", "[package]\nname = \"old\"\n[dependencies]\nlog = \"0.4\"\n"),
            ("old/src/lib.rs", "pub fn go() {\n    log::go();\n}\n"),
            (
                "pyproject.toml",
                "[tool.uv.workspace]\nmembers = [\"p\"]\n[tool.uv.sources]\nfar = { git = \"https://x.y/far\" }\n",
            ),
            (
                "p/pyproject.toml",
                "[project]\nname = \"p\"\ndependencies = [\n\"far\",\n\"near\"]\n",
            ),
            (
                "package.json",
                "{ \"workspaces\": [\"w\"], \"overrides\": {\n\"far\": { \".\": \"1\",\n\"deep\": \"owner/deep\" } } }",
            ),
            ("w/package.json", "{ \"name\": \"w\", \"dependencies\": {\n\"deep\": \"^1\" } }"),
        ],
        &[
            "Cargo.toml:4",
            "low/Cargo.toml:4",
            "low/Cargo.toml:4",
            "low/src/lib.rs:2",
            "p/pyproject.toml:4",
            "package.json:3",
            "pyproject.toml:4",
        ],
    ),
    // A package two programs share is of both. Maven takes a parent only of the right version.
    (
        "php java",
        r#"origins "registry"
        versions"#,
        &[
            (
                "a/composer.json",
                "{ \"repositories\": [{ \"type\": \"path\", \"url\": \"../in/*\" }], \"require\": {\n\"v/a\": \"*\" } }",
            ),
            (
                "b/composer.json",
                "{ \"repositories\": [{ \"type\": \"path\", \"url\": \"../in/*\" }], \"require\": {\n\"v/a\": \"*\" } }",
            ),
            ("in/a/composer.json", r#"{ "name": "v/a" }"#),
            ("pom.xml", MANAGED),
            (
                "m/pom.xml",
                "<project><parent><groupId>x</groupId><artifactId>all</artifactId><version>9</version></parent><artifactId>m</artifactId><dependencies><dependency><groupId>g</groupId><artifactId>guava</artifactId></dependency></dependencies></project>",
            ),
            (
                "z/pom.xml",
                "<project><groupId>x</groupId><artifactId>z</artifactId><dependencies><dependency><groupId>g</groupId><artifactId>guava</artifactId><version>33</version></dependency></dependencies></project>",
            ),
        ],
        &["a/composer.json:2", "b/composer.json:2"],
    ),
    // What is only needed somewhere is of no one version; what is needed by others can be named.
    (
        "python go",
        r#"versions
        layer "a" "a" { uses }
        layer "b" "b" { uses }"#,
        &[
            (
                "p/pyproject.toml",
                "[project]\nname = \"p\"\ndependencies = [\"n==1; python_version < '3'\", \"n==2; python_version >= '3'\"]\n",
            ),
            ("a/go.mod", "module x.y/a\n"),
            ("a/a.go", "package a\n\nfunc One() {}\n"),
            ("b/go.mod", "module x.y/b\nrequire x.y/a v1.0.0 // indirect\nreplace x.y/a => ../a\n"),
            ("b/b.go", "package b\n\nimport \"x.y/a\"\n\nfunc two() { a.One() }\n"),
        ],
        &["b/b.go:3"],
    ),
    // An import gives only what it has; what is not declared is not what is nearest to it; an
    // `impl` is of the type it is for; an alias may be made of another, or of where it is.
    (
        "elixir",
        r#"layer "g" "g" { uses }
        layer "s" "s" { uses }
        layer "t" "t" { uses }
        layer "b" "b" { uses }
        layer "c" "c" { uses }
        each "module" { has "function" max=3 }"#,
        &[
            (
                "g/guards.ex",
                "defmodule B.Guards do\n  defguard is_x(x) when x\n  def given(x), do: x\nend\n",
            ),
            (
                "s/shop.ex",
                "defmodule Shop do\n  def run(x), do: x\n  def run(0, 1), do: 1\n  def run(x, y), do: y\n  def run(x, y, z), do: z\nend\n\ndefmodule Error do\nend\n",
            ),
            (
                "t/two.ex",
                "defmodule A.Two do\n  defimpl Enumerable do\n    def count(x), do: x\n    def member(x, y), do: x\n    def reduce(x, y), do: x\n    def slice(x), do: x\n  end\nend\n",
            ),
            (
                "b/uses.ex",
                "defmodule B.Uses do\n  import B.Guards\n  alias Shop, as: Store\n  alias Store.Deep\n  alias __MODULE__.Error\n\n  def all(x) do\n    length(x)\n    String.length(x)\n    Enumerable.count(x)\n    Shop.Arch.insert(x)\n    Error.new(x)\n    Deep.go(x)\n  end\nend\n",
            ),
            (
                "c/uses.ex",
                "defmodule C.Uses do\n  import B.Guards\n  alias Shop, as: Store\n\n  def all(x) do\n    given(x)\n    Store.run(x)\n  end\nend\n",
            ),
        ],
        &["b/uses.ex:2", "b/uses.ex:3", "c/uses.ex:2", "c/uses.ex:3"],
    ),
    // What is taken instead may be of the project, or be said as the root itself needs it; in Go
    // what one module of a workspace replaces is replaced for all.
    (
        "python javascript go",
        r#"origins "registry" "#,
        &[
            (
                "pyproject.toml",
                "[tool.uv.workspace]\nmembers = [\"p\", \"lib\"]\n[tool.uv.sources]\nlib = { workspace = true }\n",
            ),
            ("lib/pyproject.toml", "[project]\nname = \"lib\"\n"),
            ("p/pyproject.toml", "[project]\nname = \"p\"\ndependencies = [\n\"lib\"]\n"),
            (
                "q/pyproject.toml",
                "[project]\nname = \"q\"\ndependencies = [\"near\"]\n[tool.poetry.dependencies]\nnear = { path = \"../near\" }\n",
            ),
            (
                "package.json",
                "{ \"workspaces\": [\"w\"], \"dependencies\": {\n\"far\": \"file:./far\" },\n\"overrides\": { \"far\": \"$far\" } }",
            ),
            ("w/package.json", "{ \"dependencies\": {\n\"far\": \"^1\" } }"),
            ("go.work", "use (\n\t./a\n\t./b\n)\n"),
            ("a/go.mod", "module x.y/a\nreplace x.y/far => ../far\n"),
            ("b/go.mod", "module x.y/b\nrequire x.y/far v1.0.0\n"),
        ],
        &[
            "a/go.mod:2",
            "b/go.mod:2",
            "p/pyproject.toml:4",
            "package.json:2",
            "package.json:3",
            "q/pyproject.toml:3",
            "w/package.json:2",
        ],
    ),
    // Of the packages around a file, only those it says one by one are open to it; what comes
    // with everything of something unknown may be any name; `a => _` gives none.
    (
        "scala",
        r#"layer "one" "one" { uses }
        layer "two" "two" { uses }
        layer "a" "a" { uses }
        layer "b" "b" { uses }
        layer "c" "c" { uses }
        layer "d" "d" { uses }
        layer "e" "e" { uses }
        layer "f" "f" { uses }"#,
        &[
            ("one/One.scala", "package app\n\nclass One\nclass Other\n"),
            ("two/Two.scala", "package app.in\n\nclass Two\nobject Two { val most = 1 }\n"),
            ("a/A.scala", "package app.in\n\nclass A {\n  def f(x: One): Two = null\n}\n"),
            ("b/B.scala", "package app\npackage in\n\nclass B {\n  def f(x: One): Two = null\n}\n"),
            (
                "c/C.scala",
                "package app.in\n\nimport far.away._\n\nclass C {\n  def f(x: Two) = 1\n}\n",
            ),
            (
                "d/D.scala",
                "package other\n\nimport app.{Other => _, _}\n\nclass D {\n  def f(x: Other) = new One\n}\n",
            ),
            ("e/E.scala", "package app.in\n\nclass E {\n  class Two\n  def f(x: Two) = 1\n}\n"),
            (
                "f/F.scala",
                "package app.in\n\nclass F {\n  def f(Two: Int) = Two.toLong\n  def g = Two.most\n}\n",
            ),
        ],
        &["a/A.scala:4", "b/B.scala:5", "b/B.scala:5", "d/D.scala:3", "d/D.scala:6", "f/F.scala:5"],
    ),
    // Dart: a file passes on what it exports, not what it imports; `hide` leaves out; a class's
    // own member comes before what is in the file; what is in parts is one library.
    (
        "dart",
        r#"layer "one" "one" { uses }
        layer "two" "two" { uses }
        layer "a" "a" { uses }
        layer "b" "b" { uses }
        layer "c" "c" { uses }
        layer "d" "d" { uses }
        layer "e" "e" { uses }
        each "class" name="Wide" { has "method" min=3 max=3 }
        each "method" name="long" { lines max=3 }"#,
        &[
            ("one/pubspec.yaml", "name: one\n"),
            ("one/lib/one.dart", "class One {}\nclass Other {}\nvoid run() {}\n"),
            ("two/pubspec.yaml", "name: two\ndependencies:\n  one:\n    path: ../one\n"),
            ("two/lib/passes.dart", "export 'package:one/one.dart' hide Other;\n"),
            ("two/lib/keeps.dart", "import 'package:one/one.dart';\nclass Two {}\n"),
            ("a/pubspec.yaml", "name: a\ndependencies:\n  two:\n    path: ../two\n"),
            (
                "a/lib/a.dart",
                "import 'package:two/passes.dart';\nfinal a = One();\nfinal b = Other();\n",
            ),
            ("b/b.dart", "import '../two/lib/keeps.dart';\nfinal a = One();\n"),
            (
                "c/c.dart",
                "import '../one/lib/one.dart' show run;\nclass C {\n  void run() {}\n  void go() => run();\n}\n",
            ),
            (
                "d/d.dart",
                "part 'part.dart';\nclass Wide {\n  void one() {}\n  void two() {}\n  int get long {\n    final x = 1;\n    return x;\n  }\n}\n",
            ),
            ("d/part.dart", "part of 'd.dart';\nfinal w = Wide();\n"),
            (
                "e/e.dart",
                "import '../one/lib/one.dart' as one;\nvoid f(one.One x) {\n  final run = 1;\n  run.toString();\n}\n",
            ),
        ],
        &[
            "a/lib/a.dart:1",
            "a/pubspec.yaml:3",
            "b/b.dart:1",
            "c/c.dart:1",
            "d/d.dart:5",
            "e/e.dart:1",
            "two/lib/keeps.dart:1",
            "two/lib/passes.dart:1",
            "two/pubspec.yaml:3",
        ],
    ),
    // A name is what is nearest: a field, something nested, what a type inherits, when that is
    // known; only then an import, and last what is beside the file.
    (
        "scala",
        r#"layer "db" "db" { uses }
        layer "own" "own" { uses }
        layer "up" "up" { uses }
        layer "root" "root" { uses }
        layer "far" "far" { uses }
        each "function|method" name="two|gen|*late" { params max=1 }
        each "field" public=#true { name "shown|name|db" }
        each "function" { lines max=2 }"#,
        &[
            (
                "db/Db.scala",
                "package app\n\npackage object db {\n  def run(x: Int) = x\n}\nobject Pool { def open() = 1 }\nclass Coin { def make() = 1 }\n",
            ),
            (
                "own/Own.scala",
                "package app\n\nclass Own(db: Store) {\n  def go() = db.run(1)\n}\nclass Val {\n  val db = make()\n  def go() = db.run(1)\n}\nobject Out {\n  object Pool extends Store\n  def go() = Pool.open()\n}\n",
            ),
            (
                "up/Up.scala",
                "package app\n\nclass Up extends Outside {\n  def go() = db.run(1)\n}\ntrait Has { val db = 1 }\nclass Down extends Has {\n  def go() = db.run(1)\n}\n",
            ),
            (
                "root/Root.scala",
                "package other\n\nimport _root_.app.Pool\n\nclass Root {\n  def go() = Pool.open()\n}\n",
            ),
            (
                "far/Far.scala",
                "package far\n\ndef two(a: Int)(b: String) = 1\ndef gen[T](a: T, b: T) = a\nclass Order(id: Int, val shown: Int)(x: Int)\ncase class Item(name: String)\ngiven Show[Int] with\n  def show(x: Int) =\n    val y = x\n    y\n",
            ),
        ],
        &["far/Far.scala:3", "far/Far.scala:4", "far/Far.scala:8", "root/Root.scala:3"],
    ),
    // A contract's own comes before what it imports, and so does what it inherits.
    (
        "solidity",
        r#"layer "free" "free" { uses }
        layer "a" "a" { uses }
        layer "b" "b" { uses }
        layer "c" "c" { uses }
        each "method" name="few" { params max=1 }"#,
        &[
            ("free/Free.sol", "function total() pure returns (uint) { return 1; }\n"),
            (
                "a/A.sol",
                "import {total as sum} from \"../free/Free.sol\";\ncontract A {\n  uint sum;\n  function few(uint, address) public { sum; }\n}\n",
            ),
            ("b/Base.sol", "contract Base { function total() internal {} }\n"),
            (
                "b/B.sol",
                "import \"./Base.sol\";\nimport \"../free/Free.sol\";\ncontract B is Base { function f() public { total(); } }\n",
            ),
            (
                "c/C.sol",
                "import \"../free/Free.sol\";\ncontract C { function f() public { total(); } }\n",
            ),
        ],
        &["a/A.sol:1", "a/A.sol:4", "b/B.sol:2", "c/C.sol:1"],
    ),
    // What passes on everything of a module that only a macro declares does not go round for
    // ever; what a macro needs is in nothing that uses it.
    (
        "rust",
        r#"layer "a" "a" {
            uses
            carries "serde"
        }
        layer "b" "b" { uses }"#,
        &[
            (
                "a/Cargo.toml",
                "[package]\nname = \"a\"\n[dependencies]\nserde = \"1\"\nmac = { path = \"../mac\" }\n",
            ),
            (
                "a/src/lib.rs",
                "make!();\npub use crate::gen::*;\npub use crate::more::*;\npub mod more;\nfn f() {\n    thing();\n    other();\n}\n",
            ),
            ("a/src/more.rs", "pub use crate::*;\npub fn other() {}\n"),
            (
                "mac/Cargo.toml",
                "[package]\nname = \"mac\"\n[lib]\nproc-macro = true\n[dependencies]\nsyn = \"2\"\n",
            ),
            ("b/Cargo.toml", "[package]\nname = \"b\"\n[dependencies]\na = { path = \"../a\" }\n"),
            ("b/src/lib.rs", "fn f() {\n    a::other();\n}\n"),
        ],
        &["b/Cargo.toml:4", "b/src/lib.rs:2"],
    ),
    // A manifest of another kind in between is no parent.
    (
        "rust java",
        r#"origins "registry""#,
        &[
            ("Cargo.toml", "[workspace.dependencies]\nserde = \"1\"\n"),
            ("in/pom.xml", "<project><artifactId>x</artifactId><groupId>x</groupId></project>"),
            (
                "in/a/Cargo.toml",
                "[package]\nname = \"a\"\n[dependencies]\nserde.workspace = true\n",
            ),
        ],
        &[],
    ),
    // `workspace` says where the root is.
    (
        "rust",
        r#"origins "registry""#,
        &[
            ("ws/Cargo.toml", "[workspace.dependencies]\nserde = \"1\"\n"),
            (
                "a/Cargo.toml",
                "[package]\nname = \"a\"\nworkspace = \"../ws\"\n[dependencies]\nserde.workspace = true\n",
            ),
        ],
        &[],
    ),
    // A parent that is published, and one that is there but is another: neither is known.
    (
        "java",
        "versions",
        &[
            ("pom.xml", MANAGED),
            (
                "a/pom.xml",
                "<project><parent><groupId>s</groupId><artifactId>boot</artifactId><relativePath/></parent><artifactId>a</artifactId><dependencies><dependency><groupId>g</groupId><artifactId>guava</artifactId></dependency></dependencies></project>",
            ),
            (
                "b/pom.xml",
                "<project><parent><groupId>s</groupId><artifactId>boot</artifactId></parent><artifactId>b</artifactId><dependencies><dependency><groupId>g</groupId><artifactId>guava</artifactId></dependency></dependencies></project>",
            ),
            (
                "c/pom.xml",
                "<project><groupId>x</groupId><artifactId>c</artifactId><dependencies><dependency><groupId>g</groupId><artifactId>guava</artifactId><version>33</version></dependency></dependencies></project>",
            ),
        ],
        &[],
    ),
    // What the parent's parent manages counts, its scope too.
    (
        "java",
        r#"versions
        deny "t:junit""#,
        &[
            ("pom.xml", MANAGED),
            (
                "m/pom.xml",
                "<project><parent><groupId>x</groupId><artifactId>all</artifactId></parent><artifactId>m</artifactId></project>",
            ),
            (
                "m/a/pom.xml",
                "<project><parent><groupId>x</groupId><artifactId>m</artifactId></parent><artifactId>a</artifactId><dependencies>\n<dependency><groupId>g</groupId><artifactId>guava</artifactId></dependency>\n<dependency><groupId>t</groupId><artifactId>junit</artifactId></dependency></dependencies></project>",
            ),
            (
                "z/pom.xml",
                "<project><groupId>x</groupId><artifactId>z</artifactId><dependencies><dependency><groupId>g</groupId><artifactId>guava</artifactId><version>33</version></dependency></dependencies></project>",
            ),
        ],
        &["z/pom.xml:1"],
    ),
    // Needed whatever it is named with, and whenever it is.
    (
        "java",
        r#"deny "*:evil""#,
        &[(
            "pom.xml",
            "<project><artifactId>a</artifactId><dependencies>\n<dependency><groupId>${up}</groupId><artifactId>evil</artifactId></dependency></dependencies><profiles><profile><dependencies>\n<dependency><groupId>p</groupId><artifactId>evil</artifactId></dependency></dependencies></profile></profiles></project>",
        )],
        &["pom.xml:2", "pom.xml:3"],
    ),
    // Each way to take something from elsewhere after all.
    (
        "rust go python javascript php",
        r#"origins "registry""#,
        &[
            (
                "r/Cargo.toml",
                "[package]\nname = \"r\"\n[patch.crates-io]\nlog = { git = \"https://x.y/log\" }\n",
            ),
            ("g/go.mod", "module g\nrequire x.y/a v1\nreplace x.y/b => x.y/fork v1\n"),
            (
                "p/pyproject.toml",
                "[project]\nname = \"p\"\ndependencies = [\n\"near\"]\n[tool.uv.sources]\nnear = { git = \"https://x.y/near\" }\n",
            ),
            ("j/package.json", "{ \"name\": \"j\",\n\"overrides\": { \"far\": \"owner/far\" } }"),
            (
                "h/composer.json",
                "{ \"repositories\": [\n{ \"type\": \"vcs\", \"url\": \"https://x.y/z\" }] }",
            ),
        ],
        &[
            "g/go.mod:3",
            "h/composer.json:2",
            "j/package.json:2",
            "p/pyproject.toml:4",
            "r/Cargo.toml:4",
        ],
    ),
    // Code names a library, which may be called something else than its package.
    (
        "rust",
        r#"unused
        layer "a" "a" { uses }
        layer "lib" "lib" { uses }"#,
        &[
            (
                "a/Cargo.toml",
                "[package]\nname = \"a\"\n[dependencies]\nmy-lib = { path = \"../lib\" }\nmd5 = { package = \"md-5\", version = \"1\" }\n",
            ),
            ("a/src/lib.rs", "pub fn go() {\n    mine::go();\n    md5::go();\n}\n"),
            ("lib/Cargo.toml", "[package]\nname = \"my-lib\"\n[lib]\nname = \"mine\"\n"),
            ("lib/src/lib.rs", "pub fn go() {}\n"),
        ],
        &["a/Cargo.toml:4", "a/src/lib.rs:2"],
    ),
    // A path says which of two of one name, and a version that it is neither.
    (
        "rust",
        r#"layer "a" "a" { uses }
        layer "x" "x" { uses }
        layer "y" "y" { uses }"#,
        &[
            (
                "a/Cargo.toml",
                "[package]\nname = \"a\"\n[dependencies]\nnear = { path = \"../x/near\" }\nlog = \"1\"\n",
            ),
            ("a/src/lib.rs", "pub fn go() {\n    near::go();\n    log::go();\n}\n"),
            ("x/near/Cargo.toml", "[package]\nname = \"near\"\n"),
            ("x/near/src/lib.rs", "pub fn go() {}\n"),
            ("y/near/Cargo.toml", "[package]\nname = \"near\"\n"),
            ("y/near/src/lib.rs", "pub fn go() {}\n"),
            ("y/log/Cargo.toml", "[package]\nname = \"log\"\n"),
            ("y/log/src/lib.rs", "pub fn go() {}\n"),
        ],
        &["a/Cargo.toml:4", "a/src/lib.rs:2"],
    ),
    // What will do for who takes it is no version of its own.
    (
        "javascript python",
        "versions",
        &[
            (
                "package.json",
                r#"{ "peerDependencies": { "react": ">=18" }, "devDependencies": { "react": "^19" } }"#,
            ),
            ("a/pyproject.toml", "[project]\nname = \"a\"\ndependencies = [\"PyYAML>=6\"]\n"),
            ("b/pyproject.toml", "[project]\nname = \"b\"\ndependencies = [\n\"pyyaml>=5\"]\n"),
        ],
        &["b/pyproject.toml:4"],
    ),
    // An extra is for who takes the package; a tool is of the longest module; PHP is no package.
    (
        "python go php",
        r#"deny "psycopg" "x.y/tools"
        external"#,
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"a\"\n[project.optional-dependencies]\npg = [\n\"psycopg\"]\n",
            ),
            (
                "go.mod",
                "module g\nrequire x.y/tools v1\nrequire x.y/tools/gopls v1 // indirect\ntool x.y/tools/gopls\n",
            ),
            ("composer.json", r#"{ "require": { "php": "^8", "ext-json": "*" } }"#),
        ],
        &["go.mod:2", "go.mod:2", "pyproject.toml:5", "pyproject.toml:5"],
    ),
];

const MANAGED: &str = "<project><groupId>x</groupId><artifactId>all</artifactId><version>1</version><dependencyManagement><dependencies>
<dependency><groupId>g</groupId><artifactId>guava</artifactId><version>32</version></dependency>
<dependency><groupId>t</groupId><artifactId>junit</artifactId><version>4</version><scope>test</scope></dependency>
</dependencies></dependencyManagement></project>";

#[test]
fn manifests_mean_what_their_managers_say() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize()?;
    let cache = Cache::locate()?;
    let mut wrong = Vec::new();
    for (place, (languages, lines, files, expected)) in CASES.iter().enumerate() {
        let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("packages/{place}"));
        if place.exists() {
            remove_dir_all(&place)?;
        }
        create_dir_all(&place)?;
        Repository::init(&place)?;
        let top = root.display();
        let mut spec = String::new();
        for language in languages.split(' ') {
            writeln!(spec, "language \"{top}/domain/parsing/languages/{language}.toml\"")?;
        }
        for rule in [
            "uses", "origins", "versions", "deny", "unused", "external", "each", "carries",
            "cycles", "resolved",
        ] {
            let used = lines.lines().any(|line| line.split_whitespace().any(|word| word == rule));
            if used {
                writeln!(
                    spec,
                    "rule \"{rule}\" \"{top}/target/wasm32-wasip2/release/{rule}.wasm\""
                )?;
            }
        }
        create_dir_all(place.join(".stopslop"))?;
        fs::write(place.join(".stopslop/stopslop.spec"), spec + lines)?;
        for (path, text) in *files {
            let path = place.join(path);
            create_dir_all(path.parent().context("it has no directory")?)?;
            fs::write(path, text)?;
        }
        let arch = Arch::open(&place, &cache)?;
        arch.save(&arch.pin(&DigestMap::default())?)?;
        let report = Linter::locked(&arch)?.lint(Trust::Programs)?;
        let about = report.findings.iter().filter(|one| one.path != ".stopslop/stopslop.spec");
        let at = |one: &Finding| format!("{}:{}", one.path, one.line.map_or(0, u32::from));
        if about.clone().map(at).ne(expected.iter().copied()) {
            let all = about.map(|one| format!("  {}: {}\n", at(one), one.message));
            wrong.push(format!("{lines}\n  expected {expected:?}\n{}", all.collect::<String>()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}
