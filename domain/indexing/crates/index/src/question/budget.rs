use crate::answer::exploration::Code;

/// The room left for code in one answer, in characters: more at once is not read.
pub(crate) struct Budget {
    /// How many characters.
    left: usize,
}

impl Budget {
    /// That of `explore`.
    pub(crate) const EXPLORE: Self = Self { left: 24_000 };

    /// `text`, where there is room left for it, which it then takes; else that there is none.
    pub(crate) fn take(&mut self, text: String) -> Code {
        match self.left.checked_sub(text.chars().count()) {
            Some(left) => {
                self.left = left;
                Code::Whole(text)
            }
            None => Code::NoRoom,
        }
    }
}
