use std::marker::PhantomData;

use crate::exchange::Exchange;
use crate::wire::{self, Fraction, WireError};

const DECIMALS: u32 = 2;
const SCALE: u64 = 10u64.strict_pow(DECIMALS);

/// Contract quantity stored as hundredths. 1 contract = 100.
///
/// [`Exchange::CONTRACT_DECIMALS`] is the exact number of wire digits.
/// Kalshi uses 2, so `"1.5"` is accepted and written back as `"1.50"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Contracts<E>(u64, PhantomData<E>);

impl<E> Contracts<E> {
    pub const ZERO: Self = Self(0, PhantomData);
    pub const MIN_INCREMENT: Self = Self(1, PhantomData);

    pub const fn from_whole(n: u64) -> Option<Self> {
        match n.checked_mul(SCALE) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn from_hundredths(n: u64) -> Self {
        Self(n, PhantomData)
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
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// Add a delta stored in the same hundredths. The delta's venue does not
    /// have to match. `None` when the result would be negative.
    pub const fn apply_delta<V>(self, delta: ContractDelta<V>) -> Option<Self> {
        match self.0.checked_add_signed(delta.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }
}

impl<E> Default for Contracts<E> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<E: Exchange> Contracts<E> {
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::Exact(E::CONTRACT_DECIMALS), DECIMALS, false)?;
        u64::try_from(raw)
            .map(Self::from_hundredths)
            .map_err(|_| WireError::Overflow)
    }

    pub fn to_wire(self) -> Result<String, WireError> {
        wire::format_value(
            self.0 as i128,
            Fraction::Exact(E::CONTRACT_DECIMALS),
            DECIMALS,
        )
    }
}

#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<E: Exchange> serde::Serialize for Contracts<E> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_wire().map_err(serde::ser::Error::custom)?)
    }
}

#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for Contracts<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}

/// Signed contract quantity, stored as hundredths like [`Contracts`].
///
/// Inbound only. Kalshi parses the same 2-decimal strings as [`Contracts`],
/// including a leading minus. There is no outbound encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContractDelta<E>(i64, PhantomData<E>);

impl<E> ContractDelta<E> {
    pub const fn from_hundredths(n: i64) -> Self {
        Self(n, PhantomData)
    }

    pub const fn hundredths(self) -> i64 {
        self.0
    }
}

impl<E: Exchange> ContractDelta<E> {
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::Exact(E::CONTRACT_DECIMALS), DECIMALS, true)?;
        i64::try_from(raw)
            .map(Self::from_hundredths)
            .map_err(|_| WireError::Overflow)
    }
}

#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for ContractDelta<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}