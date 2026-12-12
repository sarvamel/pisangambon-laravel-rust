//! Recipe events dispatched after the write commits.

use laravel::event::Event;

/// A recipe version became the active version for its product and variant.
#[derive(Clone, Debug, Event)]
pub struct RecipeActivated {
    /// The activated version.
    pub recipe_id: i64,
    /// The product item the recipe produces.
    pub product_item_id: i64,
    /// The item the active version yields.
    pub output_item_id: i64,
}
