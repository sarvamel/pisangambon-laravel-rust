use crate::support::ExplosionLine;

/// The ingredient totals of an exploded recipe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Explosion {
    /// The totals, ordered by item key.
    pub lines: Vec<ExplosionLine>,
    /// Conditions that did not stop the explosion, such as a sub-recipe that
    /// could not be matched by unit.
    pub warnings: Vec<String>,
}
