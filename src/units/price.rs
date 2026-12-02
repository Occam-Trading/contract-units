use std::marker::PhantomData;

use crate::exchange::Exchange;
use crate::wire::{self, Fraction, WireError};

/// Microdollars per dollar. A 4-decimal wire price lands on a multiple of 100.
const DECIMALS: u32 = 6;
const UNITS_PER_CENT: u64 = 10_000;
const UNITS_PER_DOLLAR: u64 = 1_000_000;

/// A non-negative contract price, stored as microdollars.
///
/// One dollar is `1_000_000`. One cent is `10_000`. The value is a `u64` plus
/// a zero-sized venue tag. Ordering is the numeric order of the price.
///
/// `E` selects the wire width via [`Exchange::PRICE_DECIMALS`]. Kalshi writes
/// exactly four places, a tick of `$0.0001` (100 microdollars). `"0.55"` is
/// accepted and returned as `"0.5500"`.
///
/// The type does not clamp to the `$0`–`$1` band of a binary contract. A
/// price above one dollar can be stored; [`Self::complement`] returns [`None`]
/// for it. Rejecting a price outside a market's band is the caller's job,
/// before the order is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Price<E>(u64, PhantomData<E>);

impl<E> Price<E> {
    /// Zero.
    pub const ZERO: Self = Self(0, PhantomData);

    /// One cent: `10_000` microdollars. Kalshi writes this as `"0.0100"`.
    pub const ONE_CENT: Self = Self(UNITS_PER_CENT, PhantomData);

    /// One dollar: `1_000_000` microdollars. Kalshi writes this as `"1.0000"`.
    pub const ONE_DOLLAR: Self = Self(UNITS_PER_DOLLAR, PhantomData);

    /// One microdollar.
    ///
    /// This is finer than Kalshi's wire tick. [`Self::to_wire`] returns
    /// [`WireError::Inexact`] for a Kalshi price that is not a multiple of
    /// 100 microdollars.
    pub const MIN_INCREMENT: Self = Self(1, PhantomData);

    /// `n` whole dollars, in microdollars.
    ///
    /// `None` when `n * 1_000_000` exceeds [`u64::MAX`]. Values above one
    /// dollar are still constructed; this is not a range check.
    pub const fn from_dollars(n: u64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_DOLLAR) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// `n` cents. One cent is `10_000` microdollars, which is on Kalshi's tick.
    ///
    /// `None` when `n * 10_000` exceeds [`u64::MAX`].
    pub const fn from_cents(n: u64) -> Option<Self> {
        match n.checked_mul(UNITS_PER_CENT) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// Raw microdollars, with no tick check.
    ///
    /// A value that is not a multiple of the venue's wire quantum fails
    /// [`Self::to_wire`]. Prefer [`Self::from_wire`], [`Self::from_cents`], or
    /// [`Self::from_dollars`] for anything that will be sent to a venue.
    pub const fn from_num(n: u64) -> Self {
        Self(n, PhantomData)
    }

    /// Stored microdollars. `550_000` is `$0.55`.
    pub const fn microdollars(self) -> u64 {
        self.0
    }

    /// Whole cents, dropping any remainder below one cent.
    ///
    /// `10_000` microdollars is one cent. `19_999` returns `1`, not `2`. Do
    /// not use this to size an order; the dropped fraction is real money
    /// relative to a microdollar fee.
    pub const fn cents(self) -> u64 {
        self.0 / UNITS_PER_CENT
    }

    /// `true` when the price is a whole number of cents.
    pub const fn is_whole_cent(self) -> bool {
        self.0.is_multiple_of(UNITS_PER_CENT)
    }

    /// `true` when the price is a whole number of dollars.
    pub const fn is_whole_dollar(self) -> bool {
        self.0.is_multiple_of(UNITS_PER_DOLLAR)
    }

    /// The other side of a binary contract: one dollar minus this price.
    ///
    /// `None` when `self` is above one dollar, including by a single
    /// microdollar. One dollar complements to zero. The result is not rounded
    /// to the venue tick; a tick-aligned price stays tick-aligned because one
    /// dollar is a multiple of every coarser tick.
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
    /// Parse a non-negative price string at this venue's width.
    ///
    /// Fewer fractional digits than [`Exchange::PRICE_DECIMALS`] are scaled
    /// into microdollars. Kalshi accepts at most four: `"0.55"` and
    /// `"0.5500"` are both `550_000` microdollars. A fifth digit is an error,
    /// including a trailing zero.
    ///
    /// # Errors
    ///
    /// * [`WireError::TooManyDecimals`] when the fraction is longer than the venue.
    /// * [`WireError::Negative`] when the string has a leading minus.
    /// * [`WireError::Invalid`] when the text is not a plain decimal.
    /// * [`WireError::Overflow`] when the scaled price exceeds [`u64::MAX`].
    /// * [`WireError::Inexact`] when the venue claims more than 6 decimals.
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::Exact(E::PRICE_DECIMALS), DECIMALS, false)?;
        u64::try_from(raw)
            .map(Self::from_num)
            .map_err(|_| WireError::Overflow)
    }

    /// Write exactly [`Exchange::PRICE_DECIMALS`] fractional digits.
    ///
    /// Kalshi writes four. The stored microdollars must be a multiple of
    /// `10^(6 - PRICE_DECIMALS)` (100 on Kalshi). Otherwise the string would
    /// drop a fraction of the tick and this returns [`WireError::Inexact`].
    /// Do not send that order.
    pub fn to_wire(self) -> Result<String, WireError> {
        wire::format_value(self.0 as i128, Fraction::Exact(E::PRICE_DECIMALS), DECIMALS)
    }
}

/// Serializes with [`Price::to_wire`]. A price finer than the venue tick
/// fails the serialize call instead of being rounded.
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<E: Exchange> serde::Serialize for Price<E> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_wire().map_err(serde::ser::Error::custom)?)
    }
}

/// Deserializes a decimal string through [`Price::from_wire`].
///
/// A JSON number is rejected, so a binary float cannot arrive as a price.
/// Enable the `kalshi` or `polymarket` feature.
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for Price<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}
