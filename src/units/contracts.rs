const DECIMALS: usize = 2;
const SCALE: u64 = 10u64.strict_pow(DECIMALS as u32);

/// All contract counts to be stored as u64 whole numbers. 1 Contract = 100 ContractCount
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct ContractCount(u64);
impl ContractCount {
    pub const ZERO: Self = Self(0);
    pub const MIN_INCREMENT: Self = Self(1);

    pub const fn from_whole(n: u64) -> Option<Self> {
        match n.checked_mul(SCALE) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn from_hundredths(n: u64) -> Self {
        Self(n)
    }

    pub const fn hundredths(self) -> u64 {
        self.0
    }

    pub const fn whole(self) -> u64 {
        self.0 / SCALE
    }

    pub const fn is_whole(self) -> bool {
        self.0.is_multiple_of(SCALE)
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        match self.0.checked_add(rhs.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// Apply a contracts delta object to the contract, if the result is < 0, will return none.
    pub const fn apply_delta(self, delta: ContractDelta) -> Option<Self> {
        match self.0.checked_add_signed(delta.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

pub struct ContractDelta(i64);
impl ContractDelta {
    pub const fn from_hundredths(n: i64) -> Self {Self(n)}
    pub const fn hundredths(self) -> i64 {self.0}
}