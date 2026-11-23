#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct ContractsDelta(i64);
impl ContractsDelta {
    pub const fn from_hundredths(h: i64) -> Self { Self(h) }
    pub const fn hundredths(self) -> i64 { self.0 }
}