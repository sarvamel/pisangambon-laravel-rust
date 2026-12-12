use crate::error::PisangError;

/// Multiplies an amount by a ratio and rounds half away from zero.
pub(crate) fn mul_div(amount: i64, numerator: i64, denominator: i64) -> Result<i64, PisangError> {
    if denominator <= 0 {
        return Err(PisangError::Overflow);
    }

    let numerator = i128::from(amount) * i128::from(numerator);
    let denominator = i128::from(denominator);
    let negative = numerator.is_negative();
    let magnitude = numerator.unsigned_abs();
    let denominator = u128::try_from(denominator).map_err(|_| PisangError::Overflow)?;
    let mut quotient = magnitude / denominator;
    let remainder = magnitude % denominator;

    if remainder * 2 >= denominator {
        quotient += 1;
    }

    let magnitude = i128::try_from(quotient).map_err(|_| PisangError::Overflow)?;
    let signed = if negative {
        magnitude.checked_neg().ok_or(PisangError::Overflow)?
    } else {
        magnitude
    };

    i64::try_from(signed).map_err(|_| PisangError::Overflow)
}
