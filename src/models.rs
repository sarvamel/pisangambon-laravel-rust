use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// When a recipe line is consumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Prepared before the final assembly.
    Prep,
    /// Consumed when the product is assembled.
    Final,
}

impl Stage {
    /// The name stored in the `stage` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Prep => "prep",
            Self::Final => "final",
        }
    }
}

/// A versioned recipe for a product item, optionally for one variant.
#[model(table = "pisangambon_recipes")]
pub struct Recipe {
    /// The primary key.
    pub id: i64,
    /// The unique recipe key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The product item this recipe produces.
    pub product_item_id: i64,
    /// A specific variant, or `None` for every variant.
    pub variant_id: Option<i64>,
    /// The version number within the product and variant.
    pub version: i64,
    /// The item the recipe produces, usually the product item.
    pub output_item_id: i64,
    /// How many output units one batch yields, before yield loss.
    pub output_quantity: i64,
    /// The unit of `output_quantity`.
    pub output_unit: String,
    /// The usable share of a batch in basis points, 10000 = 100%.
    pub yield_bps: i64,
    /// Whether the version can be resolved.
    #[default]
    pub active: bool,
    /// When the version starts to apply.
    pub effective_from: Timestamp,
    /// When the version stops applying.
    pub effective_to: Option<Timestamp>,
    /// When the version was created.
    pub created_at: Timestamp,
    /// When the version was last updated.
    pub updated_at: Timestamp,
}

/// One ingredient or preparation step of a recipe.
#[model(table = "pisangambon_recipe_lines")]
pub struct RecipeLine {
    /// The primary key.
    pub id: i64,
    /// The recipe.
    pub recipe_id: i64,
    /// The consumed item.
    pub item_id: i64,
    /// The quantity in `unit`.
    pub quantity: i64,
    /// The unit of `quantity`.
    pub unit: String,
    /// The unavoidable loss in basis points.
    #[default]
    pub waste_bps: i64,
    /// When the line is consumed.
    pub stage: Stage,
    /// Whether the customer may leave the line out.
    #[default]
    pub optional: bool,
}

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
