use crate::Kind;

/// Declares the word of each kind, as the spec writes it.
macro_rules! words {
    ($($kind:ident $word:literal),* $(,)?) => {
        impl Kind {
            /// Every word a kind has.
            pub const WORDS: &[&str] = &[$($word),*];

            /// Its word.
            #[must_use]
            pub const fn word(self) -> &'static str {
                match self { $(Self::$kind => $word),* }
            }
        }
    };
}

contract::kinds!(words);
