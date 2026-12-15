rule "tree" "../../../../../target/wasm32-wasip2/release/tree.wasm"

tree "app" {
    file "page.tsx" "layout.tsx" "route.ts"
    directory "_components" { file "*.tsx" case="snake" words=2 }
    directory "*" "(*)" case="kebab" { again }
    directory "[*]" "[...*]" case="camel" { again }
}
layer "crates" "crates/*" {
    tree {
        file "Cargo.toml" required=#true
        directory "src" required=#true {
            file "*.rs" case="snake" words=2
            directory "*" case="snake" { again; file "mod.rs" required=#true }
        }
        directory "assets" { any }
    }
}
