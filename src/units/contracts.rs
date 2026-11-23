use crate::units::contracts_delta::ContractsDelta;

/// 2 decimal point precision necessary.
const SCALE: u64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct Contracts(u64);
impl Contracts {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(SCALE);
    /// Minimum granularity: 0.01 contracts.
    pub const MIN_INCREMENT: Self = Self(1);

    /// From whole contracts: `from_whole(3)` is 3.00 contracts.
    pub const fn from_whole(n: u64) -> Option<Self> {
        match n.checked_mul(SCALE) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// From the raw integer: `from_hundredths(155)` is 1.55 contracts.
    pub const fn from_hundredths(h: u64) -> Self {
        Self(h)
    }

    /// The raw integer in hundredths of a contract.
    pub const fn hundredths(self) -> u64 {
        self.0
    }

    /// Whole contracts, discarding any fractional part.
    pub const fn whole(self) -> u64 {
        self.0 / SCALE
    }

    pub const fn is_whole(self) -> bool {
        self.0.is_multiple_of(SCALE)
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub const fn add(self, rhs: Self) -> Option<Self> {
        match self.0.checked_add(rhs.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn subtract(self, rhs: Self) -> Option<Self> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// Apply a signed delta. `None` if the result would go negative.
    pub const fn apply_delta(self, d: ContractsDelta) -> Option<Self> {
        match self.0.checked_add_signed(d.hundredths()) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}