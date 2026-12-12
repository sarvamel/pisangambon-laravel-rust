use laravel::model::model;

/// A change to a recipe line caused by a modifier, such as an extra shot.
#[model(table = "pisangambon_modifier_effects")]
pub struct ModifierEffect {
    /// The primary key.
    pub id: i64,
    /// The recipe.
    pub recipe_id: i64,
    /// The modifier that triggers the change.
    pub modifier_id: i64,
    /// The item whose quantity changes.
    pub item_id: i64,
    /// The change in `unit`. It may be negative.
    pub quantity_delta: i64,
    /// The unit of `quantity_delta`.
    pub unit: String,
}
