use sawomatang_laravel::{UnitCode, UnitRegistry};

use crate::error::PisangError;

pub(crate) fn unit_code(unit: &str) -> Result<UnitCode, PisangError> {
    let code = UnitCode::new(unit).map_err(|_| PisangError::InvalidUnit { unit: unit.to_owned() })?;
    UnitRegistry::standard()
        .require(&code)
        .map_err(|_| PisangError::InvalidUnit { unit: unit.to_owned() })?;
    Ok(code)
}
