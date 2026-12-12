use sawomatang_laravel::{Quantity, Rounding, UnitRegistry};

use crate::error::PisangError;
use crate::support::unit_code;

/// Converts an amount to another unit, rounding once.
pub(crate) fn convert(amount: i64, from: &str, to: &str) -> Result<i64, PisangError> {
    let registry = UnitRegistry::standard();
    let from = unit_code(from)?;
    let to = unit_code(to)?;

    Quantity::new(amount, from)
        .convert_to(&registry, &to, Rounding::HalfUp)
        .map(|quantity| quantity.amount())
        .map_err(|error| match error {
            sawomatang_laravel::SawoError::DimensionMismatch { from, to } => {
                PisangError::DimensionMismatch { from, to }
            }
            sawomatang_laravel::SawoError::UnknownUnit { code } => PisangError::InvalidUnit { unit: code },
            _ => PisangError::Overflow,
        })
}
