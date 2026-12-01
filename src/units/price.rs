const UNITS_PER_CENT: u64 = 100u64;
const UNITS_PER_DOLLAR: u64 = 10_000u64;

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
}