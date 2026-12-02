/// A venue whose decimal strings are known at compile time.
///
/// Implement this to connect a venue. The constants select wire width only.
/// Storage stays put: contract quantities have 2 decimal places, and prices
/// and dollars have 6. A constant above that storage (`CONTRACT_DECIMALS > 2`,
/// `PRICE_DECIMALS > 6`, or `DOLLAR_MAX_DECIMALS > 6`) makes every `from_wire`
/// call return [`crate::WireError::Inexact`].
///
/// [`CONTRACT_DECIMALS`] and [`PRICE_DECIMALS`] are exact output widths. Input
/// may use fewer digits. `"0.55"` is a valid 4-decimal price and is written
/// back as `"0.5500"`. [`DOLLAR_MAX_DECIMALS`] is a ceiling. Dollar output uses
/// the fewest places that still preserve the microdollar value.
///
/// [`CONTRACT_DECIMALS`]: Exchange::CONTRACT_DECIMALS
/// [`PRICE_DECIMALS`]: Exchange::PRICE_DECIMALS
/// [`DOLLAR_MAX_DECIMALS`]: Exchange::DOLLAR_MAX_DECIMALS
pub trait Exchange: Copy + Send + Sync + 'static {
    /// Fractional digits written on a contract-quantity string.
    ///
    /// [`crate::ContractDelta`] uses this same width on the way in.
    const CONTRACT_DECIMALS: u32;

    /// Fractional digits written on a price string.
    ///
    /// The matching storage quantum is `10^(6 - PRICE_DECIMALS)` microdollars.
    /// A Kalshi value of 4 means prices must be multiples of 100 microdollars
    /// (`$0.0001`) or [`crate::Price::to_wire`] returns
    /// [`crate::WireError::Inexact`].
    const PRICE_DECIMALS: u32;

    /// Most fractional digits a dollar string may carry.
    ///
    /// Fees are why this is larger than a typical cash notional. Both still
    /// decode into [`crate::Dollars`].
    const DOLLAR_MAX_DECIMALS: u32;
}

/// Kalshi's decimal strings.
///
/// * Contract quantities and deltas: 2 decimal places.
/// * Prices: 4 decimal places. The wire quantum is `$0.0001`, which is 100
///   microdollars.
/// * Dollars: at most 6 decimal places. Fee math needs the last places; a
///   cash amount usually needs fewer. Both are [`crate::Dollars`].
///
/// Deltas parse with the contract width and are not written back out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Kalshi;

impl Exchange for Kalshi {
    const CONTRACT_DECIMALS: u32 = 2;
    const PRICE_DECIMALS: u32 = 4;
    const DOLLAR_MAX_DECIMALS: u32 = 6;
}

/// Polymarket's decimal strings.
///
/// * Contract quantities and deltas: 2 decimal places.
/// * Prices: 4 decimal places. The wire quantum is `$0.0001`, which is 100
///   microdollars.
/// * Dollars: at most 6 decimal places. Fee math needs the last places; a
///   cash amount usually needs fewer. Both are [`crate::Dollars`].
///
/// Deltas parse with the contract width and are not written back out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Polymarket;

impl Exchange for Polymarket {
    const CONTRACT_DECIMALS: u32 = 2;
    const PRICE_DECIMALS: u32 = 4;
    const DOLLAR_MAX_DECIMALS: u32 = 6;
}
