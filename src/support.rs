use laravel::time::Timestamp;
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

use crate::error::PisangError;
use crate::models::Stage;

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

/// The ingredient totals of an exploded recipe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Explosion {
    /// The totals, ordered by item key.
    pub lines: Vec<ExplosionLine>,
    /// Conditions that did not stop the explosion, such as a sub-recipe that
    /// could not be matched by unit.
    pub warnings: Vec<String>,
}

pub(crate) fn normalize_key(key: &str) -> Result<String, PisangError> {
    let key = key.trim().to_ascii_lowercase();
    if key.is_empty()
        || key.len() > 191
        || key.chars().any(char::is_whitespace)
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
    {
        return Err(PisangError::InvalidKey { key });
    }
    Ok(key)
}

pub(crate) fn normalize_name(name: &str) -> Result<String, PisangError> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.len() > 255 {
        return Err(PisangError::InvalidName { name });
    }
    Ok(name)
}

pub(crate) fn unit_code(unit: &str) -> Result<UnitCode, PisangError> {
    let code = UnitCode::new(unit).map_err(|_| PisangError::InvalidUnit { unit: unit.to_owned() })?;
    UnitRegistry::standard()
        .require(&code)
        .map_err(|_| PisangError::InvalidUnit { unit: unit.to_owned() })?;
    Ok(code)
}

/// Converts an amount to another unit, rounding once.
pub(crate) fn convert(amount: i64, from: &str, to: &str) -> Result<i64, PisangError> {
    let registry = UnitRegistry::standard();
    let from = unit_code(from)?;
    let to = unit_code(to)?;

    Quantity::new(amount, from)
        .convert_to(&registry, &to, Rounding::HalfUp)
        .map(|quantity| quantity.amount())
        .map_err(|error| match error {
            sawomatang_laravel::SawoError::DimensionMismatch { from, to } => {
                PisangError::DimensionMismatch { from, to }
            }
            sawomatang_laravel::SawoError::UnknownUnit { code } => PisangError::InvalidUnit { unit: code },
            _ => PisangError::Overflow,
        })
}

/// Multiplies an amount by a ratio and rounds half away from zero.
pub(crate) fn mul_div(amount: i64, numerator: i64, denominator: i64) -> Result<i64, PisangError> {
    if denominator <= 0 {
        return Err(PisangError::Overflow);
    }

    let numerator = i128::from(amount) * i128::from(numerator);
    let denominator = i128::from(denominator);
    let negative = numerator.is_negative();
    let magnitude = numerator.unsigned_abs();
    let denominator = u128::try_from(denominator).map_err(|_| PisangError::Overflow)?;
    let mut quotient = magnitude / denominator;
    let remainder = magnitude % denominator;

    if remainder * 2 >= denominator {
        quotient += 1;
    }

    let magnitude = i128::try_from(quotient).map_err(|_| PisangError::Overflow)?;
    let signed = if negative {
        magnitude.checked_neg().ok_or(PisangError::Overflow)?
    } else {
        magnitude
    };

    i64::try_from(signed).map_err(|_| PisangError::Overflow)
}
