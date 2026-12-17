use strum::{Display, EnumString, IntoStaticStr, VariantArray, VariantNames};

/// How general a layer is. What is more general knows nothing of what is less.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Display,
    EnumString,
    IntoStaticStr,
    VariantArray,
    VariantNames,
)]
#[strum(serialize_all = "lowercase")]
#[strum(parse_err_ty = String, parse_err_fn = unknown)]
pub enum Level {
    /// It would mean the same in any other project: next to a standard library.
    Std,
    /// Another project of a like domain could use it as it is.
    External,
    /// What this project is about.
    Domain,
    /// Where it is started, and all is put together.
    Entrypoint,
}

impl Level {
    /// Every one, the most general first.
    pub const ALL: &[Self] = <Self as VariantArray>::VARIANTS;

    /// What a spec calls it.
    #[must_use]
    pub fn word(self) -> &'static str {
        self.into()
    }
}

fn unknown(word: &str) -> String {
    let all = <Level as VariantNames>::VARIANTS.join(", ");
    format!("`{word}` is no level: {all}, the most general first")
}
