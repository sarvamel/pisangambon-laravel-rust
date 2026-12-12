use laravel::Enum;
use laravel::model::model;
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
