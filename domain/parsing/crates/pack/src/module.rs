//! The sandboxed module the linter runs: the only part that knows it is run, and how what it
//! answers is sent.

#[doc(hidden)]
pub mod bindings;

/// Makes a function the packager of its module.
#[macro_export]
macro_rules! packager {
    ($read:path $(, fits = $fits:path)? $(, gather = $gather:path)? $(, aliases = $aliases:path)?) => {
        struct Module;

        impl $crate::Guest for Module {
            fn describe(
                text: String,
                above: Vec<String>,
            ) -> Result<$crate::Manifest, String> {
                $read($crate::unmarked(&text), &above).map_err(|error| format!("{error:#}"))
            }

            fn gather(text: String) -> Result<$crate::Workspace, String> {
                $crate::packager!(@given $($gather,)? $crate::nothing)($crate::unmarked(&text))
                    .map_err(|error| format!("{error:#}"))
            }

            fn aliases(name: String, text: String) -> Result<$crate::Aliasing, String> {
                let text = $crate::unmarked(&text);
                $crate::packager!(@given $($aliases,)? $crate::none)(&name, text)
                    .map_err(|error| format!("{error:#}"))
            }

            fn fits(version: Option<String>, needed: String) -> Option<bool> {
                $crate::packager!(@given $($fits,)? $crate::unknown)(version.as_deref(), &needed)
            }
        }

        $crate::export!(Module with_types_in $crate::module::bindings);
    };
    (aliases = $aliases:path) => {
        $crate::packager!($crate::unread, aliases = $aliases);
    };
    (@given $given:path, $other:path) => { $given };
    (@given $other:path) => { $other };
}
