use std::marker::PhantomData;

use crate::exchange::Exchange;
use crate::wire::{self, Fraction, WireError};

/// Microdollars per dollar. A 4-decimal wire price lands on a multiple of 100.
const DECIMALS: u32 = 6;
const UNITS_PER_CENT: u64 = 10_000;
const UNITS_PER_DOLLAR: u64 = 1_000_000;

/// Contract price stored as microdollars.
///
/// [`Exchange::PRICE_DECIMALS`] is the exact number of wire digits.
/// Kalshi uses 4, so `"0.55"` is accepted and written back as `"0.5500"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Price<E>(u64, PhantomData<E>);

impl<E> Price<E> {
    pub const ZERO: Self = Self(0, PhantomData);
    pub const ONE_CENT: Self = Self(UNITS_PER_CENT, PhantomData);
    pub const ONE_DOLLAR: Self = Self(UNITS_PER_DOLLAR, PhantomData);
    pub const MIN_INCREMENT: Self = Self(1, PhantomData);

    pub const fn from_dollars(n: u64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_DOLLAR) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn from_cents(n: u64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_CENT) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn from_num(n: u64) -> Self {
        Self(n, PhantomData)
    }

    pub const fn microdollars(self) -> u64 {
        self.0
    }

    /// Discards sub-cent precision.
    pub const fn cents(self) -> u64 {
        self.0 / UNITS_PER_CENT
    }

    pub const fn is_whole_cent(self) -> bool {
        self.0.is_multiple_of(UNITS_PER_CENT)
    }

    pub const fn is_whole_dollar(self) -> bool {
        self.0.is_multiple_of(UNITS_PER_DOLLAR)
    }

    /// `$1.00 - self`. `None` when `self` is above one dollar.
    pub const fn complement(self) -> Option<Self> {
        match UNITS_PER_DOLLAR.checked_sub(self.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }
}

impl<E> Default for Price<E> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<E: Exchange> Price<E> {
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::Exact(E::PRICE_DECIMALS), DECIMALS, false)?;
        u64::try_from(raw)
            .map(Self::from_num)
            .map_err(|_| WireError::Overflow)
    }

    pub fn to_wire(self) -> Result<String, WireError> {
        wire::format_value(self.0 as i128, Fraction::Exact(E::PRICE_DECIMALS), DECIMALS)
    }
}

#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<E: Exchange> serde::Serialize for Price<E> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_wire().map_err(serde::ser::Error::custom)?)
    }
}

#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for Price<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}
