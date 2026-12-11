/// A `Result` whose error is [`PisangError`].
pub type PisangResult<T> = Result<T, PisangError>;

/// Why a recipe operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum PisangError {
    /// A recipe key was empty, longer than 191 bytes, or contained whitespace.
    #[error("invalid recipe key `{key}`")]
    InvalidKey {
        /// The rejected key.
        key: String,
    },
    /// A name was empty or longer than 255 bytes.
    #[error("invalid name `{name}`")]
    InvalidName {
        /// The rejected name.
        name: String,
    },
    /// The key already belongs to another recipe.
    #[error("recipe key `{key}` already exists")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
    },
    /// `output_quantity` was not positive.
    #[error("a recipe must output at least one unit, found {quantity}")]
    InvalidOutputQuantity {
        /// The rejected quantity.
        quantity: i64,
    },
    /// `yield_bps` was outside 1 to 10000.
    #[error("yield_bps must be between 1 and 10000, found {0}")]
    InvalidYield(i64),
    /// `waste_bps` was outside 0 to 10000.
    #[error("waste_bps must be between 0 and 10000, found {0}")]
    InvalidWaste(i64),
    /// A line quantity was not positive.
    #[error("a recipe line quantity must be positive, found {quantity}")]
    InvalidLineQuantity {
        /// The rejected quantity.
        quantity: i64,
    },
    /// An item code or ID did not resolve.
    #[error("item `{0}` does not exist")]
    ItemNotFound(String),
    /// A unit code is not one of the standard units.
    #[error("unknown unit `{unit}`")]
    InvalidUnit {
        /// The rejected unit.
        unit: String,
    },
    /// Two units measure different dimensions.
    #[error("cannot convert {from} to {to}")]
    DimensionMismatch {
        /// The source unit.
        from: String,
        /// The target unit.
        to: String,
    },
    /// No recipe has this ID.
    #[error("recipe {0} does not exist")]
    NotFound(i64),
    /// No active recipe matches the request.
    #[error("no active recipe for product item {0}")]
    RecipeNotFound(i64),
    /// A recipe is used inside itself.
    #[error("recipe {0} is part of a cycle")]
    RecipeCycle(i64),
    /// Sub-recipes were nested deeper than eight levels.
    #[error("recipe nesting is limited to eight levels")]
    TooDeep,
    /// An exploded quantity became negative.
    #[error("item {item_id} exploded to a negative quantity")]
    NegativeExplosion {
        /// The item that went negative.
        item_id: i64,
    },
    /// Unit arithmetic overflowed.
    #[error("recipe arithmetic overflowed")]
    Overflow,
    /// A modifier does not exist.
    #[error("modifier {0} does not exist")]
    ModifierNotFound(i64),
    /// The framework failed.
    #[error("the recipe store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for PisangError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}
