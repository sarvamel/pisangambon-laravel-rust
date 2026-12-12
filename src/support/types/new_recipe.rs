use laravel::time::Timestamp;

use crate::support::{NewModifierEffect, NewRecipeLine};

/// The values needed to create a recipe version.
#[derive(Clone, Debug)]
pub struct NewRecipe {
    /// The unique recipe key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The product item the recipe belongs to.
    pub product_item_id: i64,
    /// A specific variant, or `None` for every variant.
    pub variant_id: Option<i64>,
    /// The item the recipe produces.
    pub output_item_id: i64,
    /// How many output units one batch yields.
    pub output_quantity: i64,
    /// The unit of `output_quantity`.
    pub output_unit: String,
    /// The usable share in basis points, 10000 = 100%.
    pub yield_bps: i64,
    /// When the version starts to apply.
    pub effective_from: Option<Timestamp>,
    /// The recipe lines.
    pub lines: Vec<NewRecipeLine>,
    /// The modifier effects.
    pub modifier_effects: Vec<NewModifierEffect>,
}

impl NewRecipe {
    /// A recipe that outputs its product item.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        product_item_id: i64,
        output_quantity: i64,
        output_unit: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            product_item_id,
            variant_id: None,
            output_item_id: product_item_id,
            output_quantity,
            output_unit: output_unit.into(),
            yield_bps: 10_000,
            effective_from: None,
            lines: Vec::new(),
            modifier_effects: Vec::new(),
        }
    }

    /// Restrict the recipe to a variant.
    pub fn variant(mut self, variant_id: i64) -> Self {
        self.variant_id = Some(variant_id);
        self
    }

    /// Set the produced item when it differs from the product item.
    pub fn output_item(mut self, item_id: i64) -> Self {
        self.output_item_id = item_id;
        self
    }

    /// Set the usable share in basis points.
    pub fn yield_bps(mut self, yield_bps: i64) -> Self {
        self.yield_bps = yield_bps;
        self
    }

    /// Set when the version starts to apply.
    pub fn effective_from(mut self, at: impl Into<Timestamp>) -> Self {
        self.effective_from = Some(at.into());
        self
    }

    /// Add a line.
    pub fn line(mut self, line: NewRecipeLine) -> Self {
        self.lines.push(line);
        self
    }

    /// Add a modifier effect.
    pub fn effect(mut self, effect: NewModifierEffect) -> Self {
        self.modifier_effects.push(effect);
        self
    }
}
