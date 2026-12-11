use std::collections::BTreeMap;

use laravel::time::Timestamp;

use crate::error::{PisangError, PisangResult};
use crate::models::{ModifierEffect, Recipe, RecipeLine};
use crate::support::{Explosion, ExplosionLine, convert, mul_div};

use super::Recipes;
use super::create_version::item;

impl Recipes {
    /// Expands a recipe into ingredient totals in each item's base unit.
    ///
    /// The totals apply the output factor, line waste, recipe yield, and the
    /// selected modifier effects. Sub-recipes are expanded up to eight levels
    /// when `expand_subrecipes` is set. A cycle is rejected.
    pub async fn explode(
        &self,
        recipe_id: i64,
        output_quantity: i64,
        modifier_ids: &[i64],
        expand_subrecipes: bool,
    ) -> PisangResult<Explosion> {
        if output_quantity <= 0 {
            return Err(PisangError::InvalidOutputQuantity {
                quantity: output_quantity,
            });
        }

        let recipe = Recipe::query()
            .filter(Recipe::id.eq(recipe_id))
            .first()
            .await?
            .ok_or(PisangError::NotFound(recipe_id))?;

        let mut totals = BTreeMap::new();
        let mut warnings = Vec::new();
        let mut visited = Vec::new();
        let at = laravel::now().into();

        Box::pin(collect(
            self,
            recipe,
            output_quantity,
            modifier_ids,
            expand_subrecipes,
            &mut visited,
            0,
            at,
            &mut totals,
            &mut warnings,
        ))
        .await?;

        let mut lines = Vec::with_capacity(totals.len());

        for ((item_id, unit), quantity) in totals {
            if quantity < 0 {
                return Err(PisangError::NegativeExplosion { item_id });
            }
            let quantity = i64::try_from(quantity).map_err(|_| PisangError::Overflow)?;
            let item = item(item_id).await?;

            lines.push(ExplosionLine {
                item_id,
                item_key: item.key,
                quantity,
                unit,
            });
        }

        lines.sort_by(|left, right| left.item_key.cmp(&right.item_key));

        Ok(Explosion { lines, warnings })
    }
}

#[allow(clippy::too_many_arguments)]
async fn collect(
    recipes: &Recipes,
    recipe: Recipe,
    output_quantity: i64,
    modifier_ids: &[i64],
    expand_subrecipes: bool,
    visited: &mut Vec<i64>,
    depth: usize,
    at: Timestamp,
    totals: &mut BTreeMap<(i64, String), i128>,
    warnings: &mut Vec<String>,
) -> PisangResult<()> {
    if visited.contains(&recipe.id) {
        return Err(PisangError::RecipeCycle(recipe.id));
    }

    visited.push(recipe.id);
    let result = collect_inner(
        recipes,
        &recipe,
        output_quantity,
        modifier_ids,
        expand_subrecipes,
        visited,
        depth,
        at,
        totals,
        warnings,
    )
    .await;
    visited.pop();

    result
}

#[allow(clippy::too_many_arguments)]
async fn collect_inner(
    recipes: &Recipes,
    recipe: &Recipe,
    output_quantity: i64,
    modifier_ids: &[i64],
    expand_subrecipes: bool,
    visited: &mut Vec<i64>,
    depth: usize,
    at: Timestamp,
    totals: &mut BTreeMap<(i64, String), i128>,
    warnings: &mut Vec<String>,
) -> PisangResult<()> {
    let lines = RecipeLine::query()
        .filter(RecipeLine::recipe_id.eq(recipe.id))
        .order_by(RecipeLine::id)
        .get()
        .await?;

    for line in lines {
        let scaled = mul_div(line.quantity, output_quantity, recipe.output_quantity)?;
        let wasted = mul_div(scaled, 10_000 + line.waste_bps, 10_000)?;
        let yielded = mul_div(wasted, 10_000, recipe.yield_bps)?;
        let item = item(line.item_id).await?;
        let base_quantity = convert(yielded, &line.unit, &item.base_unit)?;

        if expand_subrecipes {
            let sub = recipes.resolve(item.id, None, at).await?;

            if let Some(sub) = sub {
                if visited.contains(&sub.id) {
                    return Err(PisangError::RecipeCycle(sub.id));
                }

                if depth >= 8 {
                    return Err(PisangError::TooDeep);
                }

                match convert(base_quantity, &item.base_unit, &sub.output_unit) {
                    Ok(sub_quantity) if sub_quantity > 0 => {
                        Box::pin(collect(
                            recipes,
                            sub,
                            sub_quantity,
                            &[],
                            expand_subrecipes,
                            visited,
                            depth + 1,
                            at,
                            totals,
                            warnings,
                        ))
                        .await?;
                        continue;
                    }
                    Ok(_) => continue,
                    Err(error) => {
                        let warning = format!("item {} stays a raw ingredient: {error}", item.key);
                        if !warnings.contains(&warning) {
                            warnings.push(warning);
                        }
                    }
                }
            }
        }

        add(totals, line.item_id, &item.base_unit, i128::from(base_quantity));
    }

    apply_modifiers(recipe.id, modifier_ids, totals).await?;

    Ok(())
}

async fn apply_modifiers(
    recipe_id: i64,
    modifier_ids: &[i64],
    totals: &mut BTreeMap<(i64, String), i128>,
) -> PisangResult<()> {
    if modifier_ids.is_empty() {
        return Ok(());
    }

    let effects = ModifierEffect::query()
        .filter(ModifierEffect::recipe_id.eq(recipe_id))
        .get()
        .await?;

    for effect in effects {
        if !modifier_ids.contains(&effect.modifier_id) {
            continue;
        }

        let item = item(effect.item_id).await?;
        let delta = convert(effect.quantity_delta, &effect.unit, &item.base_unit)?;
        add(totals, effect.item_id, &item.base_unit, i128::from(delta));
    }

    Ok(())
}

fn add(totals: &mut BTreeMap<(i64, String), i128>, item_id: i64, unit: &str, quantity: i128) {
    *totals.entry((item_id, unit.to_owned())).or_default() += quantity;
}
