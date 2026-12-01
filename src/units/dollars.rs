/// Dollar values stored as Microdollars.

const UNITS_PER_DOLLAR: i64 = 1_000_000;
const UNITS_PER_CENT: i64 = 10_000;

pub struct Dollars(i64);
impl Dollars {
    pub const ZERO: Self = Self(0);
    pub const ONE_CENT: Self = Self(UNITS_PER_CENT);
    pub const ONE_DOLLAR: Self = Self(UNITS_PER_DOLLAR);
    pub const MIN_INCREMENT: Self = Self(1);

    pub const fn from_dollars(n: i64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_DOLLAR) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn from_cents(n: i64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_CENT) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn from_num(n: i64) -> Self {
        Self(n)
    }

    pub const fn millidollars(self) -> i64 {
        self.0
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub const fn is_negative(self) -> bool {
        self.0 < 0
    }

    pub const fn add(self, dollars: Self) -> Option<Self> {
        match self.0.checked_add(dollars.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn subtract(self, dollars: Self) -> Option<Self> {
        match self.0.checked_sub(dollars.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn checked_neg(self) -> Option<Self> {
        match self.0.checked_neg() {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}