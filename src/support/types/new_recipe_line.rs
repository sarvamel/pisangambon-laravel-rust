use crate::models::Stage;

/// One line of a new recipe.
#[derive(Clone, Debug)]
pub struct NewRecipeLine {
    /// The consumed item.
    pub item_id: i64,
    /// The quantity in `unit`.
    pub quantity: i64,
    /// The unit of `quantity`.
    pub unit: String,
    /// The unavoidable loss in basis points.
    pub waste_bps: i64,
    /// When the line is consumed.
    pub stage: Stage,
    /// Whether the customer may leave the line out.
    pub optional: bool,
}

impl NewRecipeLine {
    /// A final-stage line with no waste.
    pub fn new(item_id: i64, quantity: i64, unit: impl Into<String>) -> Self {
        Self {
            item_id,
            quantity,
            unit: unit.into(),
            waste_bps: 0,
            stage: Stage::Final,
            optional: false,
        }
    }

    /// Set the waste in basis points.
    pub fn waste_bps(mut self, waste_bps: i64) -> Self {
        self.waste_bps = waste_bps;
        self
    }

    /// Set the stage.
    pub fn stage(mut self, stage: Stage) -> Self {
        self.stage = stage;
        self
    }

    /// Mark the line optional.
    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }
}
