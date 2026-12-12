use crate::error::PisangError;

pub(crate) fn normalize_key(key: &str) -> Result<String, PisangError> {
    let key = key.trim().to_ascii_lowercase();
    if key.is_empty()
        || key.len() > 191
        || key.chars().any(char::is_whitespace)
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
    {
        return Err(PisangError::InvalidKey { key });
    }
    Ok(key)
}
