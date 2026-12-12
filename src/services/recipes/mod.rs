//! Recipe services.

mod create_version;
mod explode;
mod integration;
mod resolve;

/// Creates, activates, resolves, and explodes recipes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Recipes;

impl Recipes {
    /// A recipe service with no state.
    pub fn new() -> Self {
        Self
    }
}

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> crate::PisangResult<T> {
    outcome.map_err(|error| match error.downcast_ref::<crate::PisangError>() {
        Some(error) => error.clone(),
        None => crate::PisangError::Database(error),
    })
}
