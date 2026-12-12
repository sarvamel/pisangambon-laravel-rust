use laravel::model::model;
use laravel::time::Timestamp;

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
