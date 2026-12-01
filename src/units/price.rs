const UNITS_PER_CENT: u64 = 10_000;
const UNITS_PER_DOLLAR: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct Price(u64);
impl Price {
    pub const ZERO: Self = Self(0);
    pub const ONE_CENT: Self = Self(UNITS_PER_CENT);
    pub const ONE_DOLLAR: Self = Self(UNITS_PER_DOLLAR);
    pub const MIN_INCREMENT: Self = Self(1);

    pub const fn from_dollars(n: u64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_DOLLAR) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn from_cents(n: u64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_CENT) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn from_num(n: u64) -> Self {
        Self(n)
    }

    pub const fn millidollars(self) -> u64 {
        self.0
    }

    /// Discards sub-cent precision. Math should only be done with native centicents.
    pub const fn cents(self) -> u64 {
        self.0 / UNITS_PER_CENT
    }

    pub const fn is_whole_cent(self) -> bool {
        self.0.is_multiple_of(UNITS_PER_CENT)
    }

    pub const fn is_whole_dollar(self) -> bool {
        self.0.is_multiple_of(UNITS_PER_DOLLAR)
    }

    /// $1.00 - self: the YES price implied by a NO price, and vice versa.
    /// `None` if above $1. Stays a multiple of 10, so the invariant holds.
    pub const fn complement(self) -> Option<Self> {
        match UNITS_PER_DOLLAR.checked_sub(self.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}