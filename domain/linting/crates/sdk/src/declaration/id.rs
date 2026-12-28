/// Which declaration of the project one is: Stopslop numbers them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u32);

impl Id {
    /// The declaration Stopslop numbers `number`.
    pub(crate) const fn new(number: u32) -> Self {
        Self(number)
    }

    /// Its number, as Stopslop is asked by it.
    pub(crate) const fn number(self) -> u32 {
        self.0
    }
}
