use std::marker::PhantomData;

use crate::exchange::Exchange;
use crate::wire::{self, Fraction, WireError};

const DECIMALS: u32 = 2;
const SCALE: u64 = 10u64.strict_pow(DECIMALS);

/// A non-negative contract quantity, stored as hundredths of a contract.
///
/// One contract is `100`. The value is a `u64` plus a zero-sized venue tag,
/// so an order book of `Contracts<Kalshi>` costs the same as an order book of
/// `u64`. Ordering, equality, and hashing use the quantity only.
///
/// `E` selects the wire string via [`Exchange::CONTRACT_DECIMALS`]. Kalshi
/// writes exactly two places: `"1.5"` is accepted and returned as `"1.50"`.
/// A position that must not go negative belongs in this type. A signed fill
/// or correction belongs in [`ContractDelta`], then
/// [`Contracts::apply_delta`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Contracts<E>(u64, PhantomData<E>);

impl<E> Contracts<E> {
    /// No contracts.
    pub const ZERO: Self = Self(0, PhantomData);

    /// The smallest stored quantity: one hundredth of a contract.
    pub const MIN_INCREMENT: Self = Self(1, PhantomData);

    /// Scale a whole-contract count into hundredths.
    ///
    /// `None` when `n * 100` exceeds [`u64::MAX`]. The quantity is left
    /// unchanged for the caller to reject; it is not saturated.
    pub const fn from_whole(n: u64) -> Option<Self> {
        match n.checked_mul(SCALE) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// A quantity already counted in hundredths.
    ///
    /// This does not validate the magnitude. At an ingest boundary use
    /// [`Self::from_wire`], which rejects a string finer than the venue.
    pub const fn from_hundredths(n: u64) -> Self {
        Self(n, PhantomData)
    }

    /// Stored hundredths. `150` is one and a half contracts.
    pub const fn hundredths(self) -> u64 {
        self.0
    }

    /// Whole contracts, discarding any fractional hundredths.
    ///
    /// `150` returns `1`. The leftover `50` is dropped, not rounded. Use this
    /// for a display that is allowed to be coarse, not for a position that
    /// must reconcile.
    pub const fn whole(self) -> u64 {
        self.0 / SCALE
    }

    /// `true` when the quantity has no fractional hundredth.
    pub const fn is_whole(self) -> bool {
        self.0.is_multiple_of(SCALE)
    }

    /// `true` when the quantity is zero.
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Add two quantities of the same venue.
    ///
    /// `None` on overflow. The sum does not wrap.
    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        match self.0.checked_add(rhs.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// Subtract `rhs`. `None` when `rhs` is greater than `self`.
    ///
    /// A position stays non-negative. Use [`Self::apply_delta`] when the
    /// adjustment is allowed to arrive as a negative number but the result
    /// still must not.
    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(Self(v, PhantomData)),
            None => None,
        }
    }

    /// Add a signed hundredth-count, which may come from another venue.
    ///
    /// `V` only records which decimal string the delta was parsed from. Both
    /// values are hundredths, so a `ContractDelta<Polymarket>` applies to a
    /// `Contracts<Kalshi>`. The result keeps `self`'s venue.
    ///
    /// `None` when the sum is negative or exceeds [`u64::MAX`]. The position
    /// is not floored at zero: a fill that would cross through zero is a
    /// reject, and the previous quantity is still in hand.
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
    /// Parse a non-negative contract string at this venue's width.
    ///
    /// Fewer fractional digits than [`Exchange::CONTRACT_DECIMALS`] are scaled
    /// up. Extra digits, a leading minus, an exponent, a leading `+`, and
    /// surrounding whitespace are errors. `"1.500"` is rejected for Kalshi
    /// even though the extra zero does not change the value.
    ///
    /// # Errors
    ///
    /// * [`WireError::TooManyDecimals`] when the fraction is longer than the venue.
    /// * [`WireError::Negative`] when the string has a leading minus.
    /// * [`WireError::Invalid`] when the text is not a plain decimal.
    /// * [`WireError::Overflow`] when the scaled quantity exceeds [`u64::MAX`].
    /// * [`WireError::Inexact`] when the venue claims more decimals than the
    ///   hundredths storage can hold.
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::Exact(E::CONTRACT_DECIMALS), DECIMALS, false)?;
        u64::try_from(raw)
            .map(Self::from_hundredths)
            .map_err(|_| WireError::Overflow)
    }

    /// Write exactly [`Exchange::CONTRACT_DECIMALS`] fractional digits.
    ///
    /// Kalshi writes two: `150` hundredths becomes `"1.50"`. Every
    /// `Contracts<Kalshi>` value formats, because storage is also two places.
    /// A venue with a coarser width returns [`WireError::Inexact`] when the
    /// hundredths are not a multiple of that width.
    pub fn to_wire(self) -> Result<String, WireError> {
        wire::format_value(
            self.0 as i128,
            Fraction::Exact(E::CONTRACT_DECIMALS),
            DECIMALS,
        )
    }
}

/// Serializes with [`Contracts::to_wire`]. The serde error is that function's
/// [`WireError`].
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<E: Exchange> serde::Serialize for Contracts<E> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_wire().map_err(serde::ser::Error::custom)?)
    }
}

/// Deserializes a decimal string through [`Contracts::from_wire`].
///
/// A JSON number is rejected. Enable the `kalshi` or `polymarket` feature.
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for Contracts<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}

/// A signed contract quantity, stored as hundredths like [`Contracts`].
///
/// This is the inbound shape of a fill or a position correction. Kalshi parses
/// the same two-decimal strings as [`Contracts`], and a leading minus is kept:
/// `"-1.5"` is `-150` hundredths. There is no `to_wire` and no `Serialize`
/// implementation, so a struct that contains a delta cannot be sent back out
/// by accident.
///
/// Apply it with [`Contracts::apply_delta`]. The delta's venue does not have
/// to match the position's venue; both are hundredths, and the position keeps
/// its own venue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContractDelta<E>(i64, PhantomData<E>);

impl<E> ContractDelta<E> {
    /// Hundredths, positive or negative. Not validated.
    ///
    /// `-150` is one and a half contracts sold. Prefer [`Self::from_wire`] on
    /// a venue payload.
    pub const fn from_hundredths(n: i64) -> Self {
        Self(n, PhantomData)
    }

    /// Stored hundredths. Negative means a decrease.
    pub const fn hundredths(self) -> i64 {
        self.0
    }
}

impl<E: Exchange> ContractDelta<E> {
    /// Parse a signed contract string at this venue's contract width.
    ///
    /// The acceptance rules match [`Contracts::from_wire`], except a leading
    /// minus is valid. The result is not an outbound message.
    ///
    /// # Errors
    ///
    /// * [`WireError::TooManyDecimals`] when the fraction is longer than the venue.
    /// * [`WireError::Invalid`] when the text is not a plain decimal.
    /// * [`WireError::Overflow`] when the scaled quantity does not fit in [`i64`].
    /// * [`WireError::Inexact`] when the venue claims more decimals than
    ///   hundredths storage can hold.
    pub fn from_wire(s: &str) -> Result<Self, WireError> {
        let raw = wire::parse(s, Fraction::Exact(E::CONTRACT_DECIMALS), DECIMALS, true)?;
        i64::try_from(raw)
            .map(Self::from_hundredths)
            .map_err(|_| WireError::Overflow)
    }
}

/// Deserializes a signed decimal string through [`ContractDelta::from_wire`].
///
/// A JSON number is rejected. This type deliberately has no [`serde::Serialize`]
/// implementation. Enable the `kalshi` or `polymarket` feature.
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
impl<'de, E: Exchange> serde::Deserialize<'de> for ContractDelta<E> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = <&str as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_wire(s).map_err(serde::de::Error::custom)
    }
}
