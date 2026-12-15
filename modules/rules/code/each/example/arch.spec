language "../../../../languages/rust.toml"
language "../../../../languages/typescript.toml"
rule "each" "../../../../../target/wasm32-wasip2/release/each.wasm"

each "trait" { has "method" max=1 }
each "function" public=#true {
    name "get_*|find_*" case="snake"
    param 1 name="conn" type="&mut *Conn"
    params max=2
    returns "Result<*"
    lines max=3
}
each "file" not="lib" { has "struct" name="{file.pascal}" min=1 max=1 }
each "struct" attribute="derive" { public #true; has "field" max=1 }
each "enum" { has "method" max=1; each "method" { params max=1 } }
each "file" path="scr/*.rs" { lines max=1 }
each "function|method" path="*.ts" { params max=1 }
