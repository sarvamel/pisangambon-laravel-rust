use crate::error::PisangError;

pub(crate) fn normalize_name(name: &str) -> Result<String, PisangError> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.len() > 255 {
        return Err(PisangError::InvalidName { name });
    }
    Ok(name)
}
