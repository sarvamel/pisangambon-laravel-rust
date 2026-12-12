/// One ingredient total after a recipe is exploded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplosionLine {
    /// The item ID.
    pub item_id: i64,
    /// The item's stable key.
    pub item_key: String,
    /// The total in the item's base unit.
    pub quantity: i64,
    /// The item's base unit code.
    pub unit: String,
}
