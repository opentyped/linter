use crate::answer::Code;

/// The room left for code in one answer, in bytes: more at once is not read.
pub(crate) struct Budget {
    /// How many bytes.
    left: usize,
}

impl Budget {
    /// That of `explore`.
    pub(crate) const EXPLORE: Self = Self { left: 24_000 };

    /// `text`, where there is room left for it, which it then takes; else that there is none.
    pub(crate) fn take(&mut self, text: String) -> Code {
        match self.left.checked_sub(text.len()) {
            Some(left) => {
                self.left = left;
                Code::Whole(text)
            }
            None => Code::NoRoom,
        }
    }
}
