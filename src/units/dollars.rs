use std::marker::PhantomData;

use crate::exchange::Exchange;
use crate::wire::{self, Fraction, WireError};

/// Microdollars per dollar. Wire precision may be coarser, never finer.
const DECIMALS: u32 = 6;
const UNITS_PER_DOLLAR: i64 = 1_000_000;
const UNITS_PER_CENT: i64 = 10_000;

/// A signed dollar amount, stored as microdollars.
///
/// One dollar is `1_000_000`. One cent is `10_000`. The sign is the caller's
/// convention: a negative fee and a negative cash balance are both
/// representable, and this type does not decide which one a message means.
///
/// Unlike [`crate::Price`], the venue declares a maximum width rather than a
/// fixed one, via [`Exchange::DOLLAR_MAX_DECIMALS`]. Kalshi allows up to 6
/// places because fees need them. `"1.25"` and `"0.012345"` are the same
/// type. Output writes only the places required to preserve the microdollar
/// value, so `"1.250000"` comes back as `"1.25"` and a 6-place fee is unchanged.
///
/// Ordering is signed numeric order. The value is an `i64` plus a zero-sized
/// venue tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Dollars<E>(i64, PhantomData<E>);

impl<E> Dollars<E> {
    /// Zero.
    pub const ZERO: Self = Self(0, PhantomData);

    /// One cent: `10_000` microdollars.
    pub const ONE_CENT: Self = Self(UNITS_PER_CENT, PhantomData);

    /// One dollar: `1_000_000` microdollars. Kalshi writes this as `"1"`.
    pub const ONE_DOLLAR: Self = Self(UNITS_PER_DOLLAR, PhantomData);

    /// One microdollar, the smallest stored amount.
    ///
    /// On Kalshi this survives a round trip, because dollar storage and the
    /// wire ceiling are both 6 places. A venue with a lower ceiling cannot
    /// write a bare microdollar; [`Self::to_wire`] returns
    /// [`WireError::Inexact`].
    pub const MIN_INCREMENT: Self = Self(1, PhantomData);

    /// `n` whole dollars. Negative `n` is a debit under the caller's sign.
    ///
    /// `None` when `n * 1_000_000` overflows [`i64`].
    pub const fn from_dollars(n: i64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_DOLLAR) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// `n` whole cents, positive or negative.
    ///
    /// `None` when `n * 10_000` overflows [`i64`].
    pub const fn from_cents(n: i64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_CENT) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// Raw microdollars, positive or negative, with no range check.
    ///
    /// Prefer [`Self::from_wire`] for a venue payload so an over-precise
    /// string is rejected before it is stored.
    pub const fn from_num(n: i64) -> Self {
        Self(n, PhantomData)
    }

    /// Stored microdollars. `12_345` is `$0.012345`. `-500_000` is `-$0.50`.
    pub const fn microdollars(self) -> i64 {
        self.0
    }

    /// `true` only for exact zero. A negative amount is not zero.
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// `true` when the amount is below zero.
    pub const fn is_negative(self) -> bool {
        self.0 < 0
    }

    /// Add. `None` on overflow, in either direction. The sum does not wrap.
    pub const fn add(self, dollars: Self) -> Option<Self> {
        match self.0.checked_add(dollars.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// Subtract. `None` on overflow. The difference does not wrap.
    pub const fn subtract(self, dollars: Self) -> Option<Self> {
        match self.0.checked_sub(dollars.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// Negate. `None` for [`i64::MIN`], which has no positive counterpart.
    ///
    /// A P&L flip should keep the previous value when this returns [`None`]
    /// rather than substituting zero.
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
    /// Parse a signed dollar string with at most this venue's maximum width.
    ///
    /// Kalshi's ceiling is 6. `"1.25"`, `"1.250000"`, `"2"`, and `"0.012345"`
    /// all parse. A seventh fractional digit is an error, and so is an
    /// exponent or a leading `+`. Trailing zeros do not change the stored
    /// microdollars: `"1.250000"` is `1_250_000`, the same as `"1.25"`.
    ///
    /// # Errors
    ///
    /// * [`WireError::TooManyDecimals`] when the fraction exceeds the venue maximum.
    /// * [`WireError::Invalid`] when the text is not a plain decimal.
    /// * [`WireError::Overflow`] when the scaled amount does not fit in [`i64`].
    /// * [`WireError::Inexact`] when the venue claims more than 6 decimals.
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::UpTo(E::DOLLAR_MAX_DECIMALS), DECIMALS, true)?;
        i64::try_from(raw)
            .map(Self::from_num)
            .map_err(|_| WireError::Overflow)
    }

    /// Write the shortest decimal that preserves every microdollar.
    ///
    /// No more than [`Exchange::DOLLAR_MAX_DECIMALS`] places are used. Whole
    /// dollars have no decimal point (`"2"`). A negative amount keeps its
    /// sign. Kalshi can write every stored value, because the ceiling matches
    /// the 6 stored places. A venue with a lower ceiling returns
    /// [`WireError::Inexact`] when the amount needs more digits than that
    /// ceiling. The amount is not rounded to make it fit.
    pub fn to_wire(self) -> Result<String, WireError> {
        wire::format_value(
            i128::from(self.0),
            Fraction::UpTo(E::DOLLAR_MAX_DECIMALS),
            DECIMALS,
        )
    }
}

/// Serializes with [`Dollars::to_wire`], trimming trailing zeros.
///
/// A value the venue cannot express fails the serialize call. It is not
/// rounded.
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<E: Exchange> serde::Serialize for Dollars<E> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_wire().map_err(serde::ser::Error::custom)?)
    }
}

/// Deserializes a signed decimal string through [`Dollars::from_wire`].
///
/// A JSON number is rejected. Enable the `kalshi` or `polymarket` feature.
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for Dollars<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}
