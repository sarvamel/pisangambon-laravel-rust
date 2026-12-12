//! The consumer integration surface for recipe versions.

use laravel::db::schema::Blueprint;

/// The table that stores recipe versions.
pub const RECIPE_TABLE: &str = "pisangambon_recipes";

/// The reference column a consumer adds for a recipe.
pub const RECIPE_COLUMN: &str = "recipe_id";

/// A typed recipe identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecipeId(i64);

impl RecipeId {
    /// Wraps a stored recipe ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<RecipeId> for i64 {
    fn from(id: RecipeId) -> Self {
        id.get()
    }
}

impl From<i64> for RecipeId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a recipe version.
pub trait HasRecipe {
    /// The recipe the model refers to, when one is set.
    fn recipe_id(&self) -> Option<RecipeId>;
}

/// Adds the indexed nullable recipe column to a consumer table.
pub fn recipe_column(table: &mut Blueprint) {
    table.big_integer(RECIPE_COLUMN).nullable();
    table.index([RECIPE_COLUMN]);
}
