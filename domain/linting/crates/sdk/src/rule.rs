use setting::Setting;

use crate::{Place, Programs, Repository, Verdict, contract};

/// What a rule that checks with `check` answers the linter for one line on one place: what it found, or why
/// the line cannot be checked. Its own refusal is told as it is; else what the line has that it never read
/// is refused.
///
/// # Errors
///
/// With why the line cannot be checked.
pub fn serve(
    check: fn(&Setting, &Place, &Repository, &Programs) -> Verdict,
    request: contract::Request,
) -> Result<Vec<contract::Finding>, String> {
    let setting: Setting =
        serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
    let found = check(&setting, &Place::from(request), &Repository::default(), &Programs::told())?;
    // What the rule did not read, it does not know: a setting is never ignored in silence.
    if let Some(refusal) = setting.unread() {
        return Err(refusal.to_string());
    }
    Ok(found.into_iter().map(contract::Finding::from).collect())
}

/// Makes a function the rule of its module. It is said in `lib.rs`.
#[macro_export]
macro_rules! rule {
    ($check:path) => {
        struct Module;

        impl $crate::contract::Guest for Module {
            fn about() -> String {
                $crate::about(include_str!("lib.rs"))
            }

            fn check(
                request: $crate::contract::Request,
            ) -> Result<Vec<$crate::contract::Finding>, String> {
                $crate::serve($check, request)
            }
        }

        $crate::contract::export!(Module with_types_in $crate::contract);
    };
}
