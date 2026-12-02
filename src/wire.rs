use std::fmt;

/// How many fractional digits the venue uses.
#[derive(Clone, Copy)]
pub(crate) enum Fraction {
    /// Write exactly this many digits. Input may use fewer, never more.
    Exact(u32),
    /// Write only the digits the value needs, and never more than this.
    UpTo(u32),
}

/// A decimal string could not be converted to or from a stored unit.
///
/// Fail the message or the order. None of these variants mean "round and
/// continue": a rounded price or fee will not reconcile with the venue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WireError {
    /// Not a plain decimal. This includes an empty string, a trailing or
    /// leading dot, an exponent (`1e-2`), a leading `+`, whitespace, commas,
    /// and any non-digit.
    Invalid,
    /// More fractional digits than the venue allows.
    ///
    /// `max` is that limit. Trailing zeros count, so `"1.500"` has three
    /// places even though it equals `1.5`.
    TooManyDecimals {
        /// Venue limit that the string exceeded.
        max: u32,
    },
    /// A leading minus on a non-negative unit.
    ///
    /// [`crate::Contracts`] and [`crate::Price`] reject a sign.
    /// [`crate::Dollars`] and [`crate::ContractDelta`] accept one.
    Negative,
    /// The magnitude does not fit in the stored integer (`u64` or `i64`).
    Overflow,
    /// Writing the value would drop digits the venue's scale cannot carry.
    ///
    /// Construct outbound prices with [`crate::Price::from_wire`],
    /// [`crate::Price::from_cents`], or [`crate::Price::from_dollars`].
    /// [`crate::Price::from_num`] skips this check.
    Inexact,
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WireError::Invalid => f.write_str("invalid decimal string"),
            WireError::TooManyDecimals { max } => write!(f, "more than {max} decimal places"),
            WireError::Negative => f.write_str("negative value"),
            WireError::Overflow => f.write_str("value does not fit"),
            WireError::Inexact => f.write_str("value is finer than the wire precision"),
        }
    }
}

impl std::error::Error for WireError {}

/// Deserialize a JSON string through `parse`.
///
/// Accepts borrowed, transient, and owned strings, so `from_str`,
/// `from_reader`, `from_value`, and escaped strings all reach `parse`.
#[cfg(any(feature = "kalshi", feature = "polymarket"))]
pub(crate) fn deserialize_str<'de, D, T>(
    deserializer: D,
    parse: fn(&str) -> Result<T, WireError>,
) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct DecimalStr<T>(fn(&str) -> Result<T, WireError>);

    impl<T> serde::de::Visitor<'_> for DecimalStr<T> {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a decimal string")
        }

        fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<T, E> {
            (self.0)(s).map_err(E::custom)
        }
    }

    deserializer.deserialize_str(DecimalStr(parse))
}

/// Parse a decimal string into an integer at `internal` fractional digits.
pub(crate) fn parse(
    input: &str,
    fraction: Fraction,
    internal: u32,
    signed: bool,
) -> Result<i128, WireError> {
    let max_frac = match fraction {
        Fraction::Exact(n) | Fraction::UpTo(n) => n,
    };
    if max_frac > internal {
        return Err(WireError::Inexact);
    }

    let (negative, rest) = match input.as_bytes().first() {
        Some(b'-') => (true, &input[1..]),
        _ => (false, input),
    };
    if negative && !signed {
        return Err(WireError::Negative);
    }
    if rest.is_empty() {
        return Err(WireError::Invalid);
    }

    let (int_part, frac_part) = match rest.split_once('.') {
        Some((int_part, frac_part)) => {
            if frac_part.is_empty() {
                return Err(WireError::Invalid);
            }
            (int_part, frac_part)
        }
        None => (rest, ""),
    };
    if frac_part.len() > max_frac as usize {
        return Err(WireError::TooManyDecimals { max: max_frac });
    }

    let mut magnitude = parse_digits(int_part)?;
    let scale = internal - frac_part.len() as u32;
    magnitude = magnitude
        .checked_mul(pow10(frac_part.len() as u32)?)
        .ok_or(WireError::Overflow)?;
    magnitude = magnitude
        .checked_add(parse_digits_or_zero(frac_part)?)
        .ok_or(WireError::Overflow)?;
    magnitude = magnitude
        .checked_mul(pow10(scale)?)
        .ok_or(WireError::Overflow)?;

    if negative {
        magnitude.checked_neg().ok_or(WireError::Overflow)
    } else {
        Ok(magnitude)
    }
}

/// Format an integer stored at `internal` fractional digits.
pub(crate) fn format_value(
    value: i128,
    fraction: Fraction,
    internal: u32,
) -> Result<String, WireError> {
    let digits = match fraction {
        Fraction::Exact(n) => n,
        Fraction::UpTo(max) => trim_digits(value, internal, max)?,
    };
    if digits > internal {
        return Err(WireError::Inexact);
    }

    let quantum = pow10(internal - digits)?;
    if value % quantum != 0 {
        return Err(WireError::Inexact);
    }
    let scaled = value / quantum;

    let negative = scaled < 0;
    let magnitude = scaled.unsigned_abs();
    let body = if digits == 0 {
        magnitude.to_string()
    } else {
        let scale = pow10(digits)? as u128;
        let int_part = magnitude / scale;
        let frac_part = magnitude % scale;
        format!("{int_part}.{frac_part:0width$}", width = digits as usize)
    };
    Ok(if negative { format!("-{body}") } else { body })
}

/// Fewest fractional digits that preserve `value`, or [`WireError::Inexact`]
/// when that would exceed `max`.
fn trim_digits(value: i128, internal: u32, max: u32) -> Result<u32, WireError> {
    if max > internal {
        return Err(WireError::Inexact);
    }
    let mut digits = 0;
    while digits < max && value % pow10(internal - digits)? != 0 {
        digits += 1;
    }
    if value % pow10(internal - digits)? != 0 {
        return Err(WireError::Inexact);
    }
    Ok(digits)
}

fn parse_digits_or_zero(input: &str) -> Result<i128, WireError> {
    if input.is_empty() {
        Ok(0)
    } else {
        parse_digits(input)
    }
}

fn parse_digits(input: &str) -> Result<i128, WireError> {
    if input.is_empty() {
        return Err(WireError::Invalid);
    }
    let mut value: i128 = 0;
    for byte in input.bytes() {
        if !byte.is_ascii_digit() {
            return Err(WireError::Invalid);
        }
        value = value.checked_mul(10).ok_or(WireError::Overflow)?;
        value = value
            .checked_add(i128::from(byte - b'0'))
            .ok_or(WireError::Overflow)?;
    }
    Ok(value)
}

fn pow10(exp: u32) -> Result<i128, WireError> {
    10i128.checked_pow(exp).ok_or(WireError::Overflow)
}
