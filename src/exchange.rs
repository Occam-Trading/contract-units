/// A venue whose wire scales are known at compile time.
///
/// Contract quantities and prices use a fixed number of decimal places.
/// Dollar amounts use at most [`Exchange::DOLLAR_MAX_DECIMALS`] places:
/// fees need the full precision, and coarser amounts share the same type.
pub trait Exchange: Copy + Send + Sync + 'static {
    /// Fractional digits on a contract-quantity string. Output always writes this many.
    const CONTRACT_DECIMALS: u32;
    /// Fractional digits on a price string. Output always writes this many.
    const PRICE_DECIMALS: u32;
    /// Most fractional digits a dollar string may carry.
    const DOLLAR_MAX_DECIMALS: u32;
}

/// Kalshi fixed-point strings.
///
/// Contracts are 2 decimal places, prices are 4, and dollar amounts are
/// anywhere from a whole number up to 6 places. Six places exist for fee
/// math; storage is microdollars either way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Kalshi;

impl Exchange for Kalshi {
    const CONTRACT_DECIMALS: u32 = 2;
    const PRICE_DECIMALS: u32 = 4;
    const DOLLAR_MAX_DECIMALS: u32 = 6;
}
