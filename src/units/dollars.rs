use std::marker::PhantomData;

use crate::exchange::Exchange;
use crate::wire::{self, Fraction, WireError};

/// Microdollars per dollar. Wire precision may be coarser, never finer.
const DECIMALS: u32 = 6;
const UNITS_PER_DOLLAR: i64 = 1_000_000;
const UNITS_PER_CENT: i64 = 10_000;

/// Dollar value stored as microdollars.
///
/// The venue declares a maximum, not a fixed width. Kalshi allows up to 6
/// decimal places because fees need them; a notional of `"1.25"` and a fee
/// of `"0.012345"` both decode into this type. Output writes only the
/// digits the value needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Dollars<E>(i64, PhantomData<E>);

impl<E> Dollars<E> {
    pub const ZERO: Self = Self(0, PhantomData);
    pub const ONE_CENT: Self = Self(UNITS_PER_CENT, PhantomData);
    pub const ONE_DOLLAR: Self = Self(UNITS_PER_DOLLAR, PhantomData);
    pub const MIN_INCREMENT: Self = Self(1, PhantomData);

    pub const fn from_dollars(n: i64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_DOLLAR) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn from_cents(n: i64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_CENT) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn from_num(n: i64) -> Self {
        Self(n, PhantomData)
    }

    pub const fn microdollars(self) -> i64 {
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
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn subtract(self, dollars: Self) -> Option<Self> {
        match self.0.checked_sub(dollars.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    pub const fn checked_neg(self) -> Option<Self> {
        match self.0.checked_neg() {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }
}

impl<E> Default for Dollars<E> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<E: Exchange> Dollars<E> {
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::UpTo(E::DOLLAR_MAX_DECIMALS), DECIMALS, true)?;
        i64::try_from(raw)
            .map(Self::from_num)
            .map_err(|_| WireError::Overflow)
    }

    pub fn to_wire(self) -> Result<String, WireError> {
        wire::format_value(
            i128::from(self.0),
            Fraction::UpTo(E::DOLLAR_MAX_DECIMALS),
            DECIMALS,
        )
    }
}

#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<E: Exchange> serde::Serialize for Dollars<E> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_wire().map_err(serde::ser::Error::custom)?)
    }
}

#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for Dollars<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}
