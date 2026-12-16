//! The words for what code is made of: the same in a language's query, in the graph, in WIT and
//! in a spec. WIT has no way to say them, so here they are said once.

/// Calls `$then` with every kind a declaration has in WIT, and its word in a spec or query.
#[macro_export]
macro_rules! kinds {
    ($then:ident) => {
        $then! {
            File "file", Module "module", Class "class", Struct "struct", Union "union",
            Interface "interface", Trait "trait", Impl "impl", Enum "enum",
            EnumMember "enum-member", TypeAlias "type-alias", Function "function",
            Method "method", Field "field", Constant "constant", Variable "variable",
            Macro "macro",
        }
    };
}

/// Calls `$then` with every shape code has in WIT, and its word in a query.
#[macro_export]
macro_rules! shapes {
    ($then:ident) => {
        $then! {
            Branch "branch", Arm "arm", Match "match", Loop "loop", Closure "closure",
            Call "call", Return "return", Literal "literal", Comment "comment",
        }
    };
}
