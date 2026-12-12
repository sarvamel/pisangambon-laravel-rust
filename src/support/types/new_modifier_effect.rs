/// A modifier effect on a new recipe.
#[derive(Clone, Debug)]
pub struct NewModifierEffect {
    /// The modifier that triggers the change.
    pub modifier_id: i64,
    /// The item whose quantity changes.
    pub item_id: i64,
    /// The change in `unit`.
    pub quantity_delta: i64,
    /// The unit of `quantity_delta`.
    pub unit: String,
}

impl NewModifierEffect {
    /// An effect caused by one modifier.
    pub fn new(modifier_id: i64, item_id: i64, quantity_delta: i64, unit: impl Into<String>) -> Self {
        Self {
            modifier_id,
            item_id,
            quantity_delta,
            unit: unit.into(),
        }
    }
}
