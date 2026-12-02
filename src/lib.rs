//! Fixed-point prices, contract quantities, and dollar amounts.
//!
//! Every value is an integer newtype. A venue decimal string is parsed at the
//! boundary, in [`Contracts::from_wire`] or serde, and that parse does not use
//! floating point. Later arithmetic is checked: overflow and a negative
//! position are [`None`] or [`WireError`], not a wrapped or rounded number.
//!
//! The venue parameter (`Contracts<Kalshi>`, `Price<Kalshi>`, and so on)
//! selects the decimal string. It is a compile-time tag and takes no space in
//! the value. Two venues are different types, so a Kalshi quantity does not
//! type-check as a Polymarket quantity. Stored scales do not change with the
//! venue: contract quantities are hundredths of a contract, and prices and
//! dollars are microdollars, where 1 dollar = 1_000_000.
//!
//! # Kalshi scales
//!
//! | Type | Stored unit | Wire string |
//! | --- | --- | --- |
//! | [`Contracts`] | 1/100 contract | exactly 2 decimal places, non-negative |
//! | [`ContractDelta`] | 1/100 contract | exactly 2 decimal places, signed; inbound only |
//! | [`Price`] | 1/1_000_000 dollar | exactly 4 decimal places, non-negative |
//! | [`Dollars`] | 1/1_000_000 dollar | at most 6 decimal places, signed |
//!
//! `"1.5"` contracts are written back as `"1.50"`. `"0.55"` prices are written
//! back as `"0.5500"`. Dollar output keeps only the digits the value needs, so
//! a fee of `"0.012345"` stays six places and a notional of `"1.250000"` is
//! written `"1.25"`. Fees and notionals are the same [`Dollars`] type.
//!
//! # Failure handling
//!
//! * Parsers reject a minus sign on [`Contracts`] and [`Price`], more
//!   fractional digits than the venue allows, exponents, a leading `+`, and
//!   surrounding whitespace. Trailing zeros count as digits: `"1.500"` is
//!   three places. With the `kalshi` or `polymarket` feature, serde accepts a
//!   string and rejects a JSON number, so a float never enters through JSON.
//! * [`Price::to_wire`] returns [`WireError::Inexact`] when the price is finer
//!   than the venue's tick. On Kalshi that tick is `$0.0001`. [`Price::from_num`]
//!   can build a price that will not serialize. An order path should construct
//!   prices with [`Price::from_wire`], [`Price::from_cents`], or
//!   [`Price::from_dollars`].
//! * [`Contracts::whole`] and [`Price::cents`] truncate toward zero. They do
//!   not round.
//! * A price is not clamped to `$0`–`$1`. [`Price::complement`] returns [`None`]
//!   above one dollar. Tick size and the market's price band are the caller's
//!   check.
//! * [`Contracts::apply_delta`] returns [`None`] rather than flooring at zero.
//!   The delta may come from another venue; both sides are hundredths.
//!
//! # Example
//!
//! ```
//! use contract_units::{ContractDelta, Contracts, Dollars, Kalshi, Price};
//!
//! fn book() -> Result<(), contract_units::WireError> {
//!     let qty = Contracts::<Kalshi>::from_wire("1.5")?;
//!     assert_eq!(qty.to_wire()?, "1.50");
//!
//!     let sold = ContractDelta::<Kalshi>::from_wire("-0.25")?;
//!     let remaining = qty.apply_delta(sold).expect("position stays non-negative");
//!     assert_eq!(remaining.hundredths(), 125);
//!
//!     let px = Price::<Kalshi>::from_wire("0.5500")?;
//!     assert_eq!(px.microdollars(), 550_000);
//!
//!     let fee = Dollars::<Kalshi>::from_wire("-0.012345")?;
//!     assert_eq!(fee.to_wire()?, "-0.012345");
//!     Ok(())
//! }
//! book().unwrap();
//! ```

mod exchange;
mod units;
mod wire;

pub use exchange::{Exchange, Kalshi, Polymarket};
pub use units::contracts::{ContractDelta, Contracts};
pub use units::dollars::Dollars;
pub use units::price::Price;
pub use wire::WireError;

#[cfg(test)]
mod kalshi_tests;
mod polymarket_tests;