//! Convert WIT inputs once at the boundary of each package reader.
use crate::{
    Fit, Manifest, Pack, Text, Workspace,
    contract::{Guest, aliases::Settings},
};

/// Local WIT export type with a statically registered callback table.
#[doc(hidden)]
pub trait Registration {
    fn handlers() -> &'static Pack;
}

impl<T: Registration> Guest for T {
    fn manifest(text: String, above: Vec<String>) -> Result<Manifest, String> {
        let above: Vec<Text> = above.iter().map(|one| Text::from(one.as_str())).collect();
        (T::handlers().manifest)(&Text::from(text.as_str()), &above)
            .map_err(|error| format!("{error:#}"))
    }

    fn workspace(text: String) -> Result<Workspace, String> {
        (T::handlers().workspace)(&Text::from(text.as_str())).map_err(|error| format!("{error:#}"))
    }

    fn alias_file(name: String, text: String) -> Result<Settings, String> {
        (T::handlers().alias_file)(&name, &Text::from(text.as_str()))
            .map_err(|error| format!("{error:#}"))
    }

    fn fits(version: Option<String>, requirement: String) -> Fit {
        (T::handlers().fits)(version.as_deref(), &requirement)
    }
}

/// Export a reader's named functions through the package WIT contract.
#[macro_export]
macro_rules! guest {
    ($($operation:ident),+ $(,)?) => {
        struct Module($crate::Pack);

        impl $crate::Registration for Module {
            fn handlers() -> &'static $crate::Pack {
                static MODULE: Module = {
                    let mut pack = $crate::Pack::DEFAULT;
                    $(pack.$operation = $operation;)+
                    Module(pack)
                };
                &MODULE.0
            }
        }

        $crate::export!(Module with_types_in $crate::contract::wit);
    };
}
