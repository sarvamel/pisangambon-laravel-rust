use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::error::{PisangError, PisangResult};
use crate::models::{ModifierEffect, Recipe, RecipeLine};
use crate::support::{NewRecipe, normalize_key, normalize_name, unit_code};
use nanasmadu_laravel::{Catalog, Item, ItemId, Modifier, ModifierId};

use super::{Recipes, unpack};

impl Recipes {
    /// Creates a recipe version with its lines and modifier effects.
    ///
    /// The version is one more than the highest version for the same product
    /// item and variant. The key is unique across the package.
    pub async fn create_version(&self, input: NewRecipe) -> PisangResult<Recipe> {
        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;
        unit_code(&input.output_unit)?;

        if input.output_quantity <= 0 {
            return Err(PisangError::InvalidOutputQuantity {
                quantity: input.output_quantity,
            });
        }

        if !(1..=10_000).contains(&input.yield_bps) {
            return Err(PisangError::InvalidYield(input.yield_bps));
        }

        if input.lines.is_empty() {
            return Err(PisangError::InvalidLineQuantity { quantity: 0 });
        }

        for line in &input.lines {
            if line.quantity <= 0 {
                return Err(PisangError::InvalidLineQuantity {
                    quantity: line.quantity,
                });
            }
            if !(0..=10_000).contains(&line.waste_bps) {
                return Err(PisangError::InvalidWaste(line.waste_bps));
            }
            unit_code(&line.unit)?;
        }

        for effect in &input.modifier_effects {
            unit_code(&effect.unit)?;
        }

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Recipe> {
            let duplicate = Recipe::query().filter(Recipe::key.eq(key.as_str())).exists().await?;

            if duplicate {
                return Err(PisangError::DuplicateKey { key: key.clone() }.into());
            }

            item(input.product_item_id).await?;
            item(input.output_item_id).await?;

            for line in &input.lines {
                item(line.item_id).await?;
            }

            for effect in &input.modifier_effects {
                item(effect.item_id).await?;
                modifier(effect.modifier_id).await?;
            }

            let previous = Recipe::query()
                .filter(Recipe::product_item_id.eq(input.product_item_id))
                .filter(Recipe::variant_id.eq(input.variant_id))
                .order_by(Recipe::version.desc())
                .first()
                .await?;

            let version = previous.map_or(1, |recipe| recipe.version + 1);
            let effective_from: Timestamp = input.effective_from.unwrap_or_else(|| laravel::now().into());

            let recipe = create!(Recipe {
                key,
                name,
                product_item_id: input.product_item_id,
                variant_id: input.variant_id,
                version,
                output_item_id: input.output_item_id,
                output_quantity: input.output_quantity,
                output_unit: input.output_unit,
                yield_bps: input.yield_bps,
                active: false,
                effective_from,
                effective_to: None,
                ..
            })
            .await?;

            for line in &input.lines {
                create!(RecipeLine {
                    recipe_id: recipe.id,
                    item_id: line.item_id,
                    quantity: line.quantity,
                    unit: line.unit.clone(),
                    waste_bps: line.waste_bps,
                    stage: line.stage,
                    optional: line.optional,
                })
                .await?;
            }

            for effect in &input.modifier_effects {
                create!(ModifierEffect {
                    recipe_id: recipe.id,
                    modifier_id: effect.modifier_id,
                    item_id: effect.item_id,
                    quantity_delta: effect.quantity_delta,
                    unit: effect.unit.clone(),
                })
                .await?;
            }

            Ok(recipe)
        })
        .await;

        unpack(outcome)
    }

    /// Activates one version and closes the previous active version for the
    /// same product item and variant.
    pub async fn activate(&self, recipe_id: i64) -> PisangResult<Recipe> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Recipe> {
            let recipe = Recipe::query()
                .filter(Recipe::id.eq(recipe_id))
                .first()
                .await?
                .ok_or(PisangError::NotFound(recipe_id))?;

            let now: Timestamp = laravel::now().into();

            update!(Recipe::query()
                .filter(Recipe::product_item_id.eq(recipe.product_item_id))
                .filter(Recipe::variant_id.eq(recipe.variant_id))
                .filter(Recipe::active.eq(true))
                .filter(Recipe::id.ne(recipe.id)) {
                active: false,
                effective_to: Some(now),
            })
            .await?;

            update!(Recipe::query().filter(Recipe::id.eq(recipe.id)) {
                active: true,
                effective_to: None,
            })
            .await?;

            Recipe::query()
                .filter(Recipe::id.eq(recipe.id))
                .first()
                .await?
                .ok_or_else(|| PisangError::NotFound(recipe_id).into())
        })
        .await;

        let recipe = unpack(outcome)?;

        crate::events::RecipeActivated {
            recipe_id: recipe.id,
            product_item_id: recipe.product_item_id,
            output_item_id: recipe.output_item_id,
        }
        .dispatch()
        .await?;

        Ok(recipe)
    }
}

pub(crate) async fn item(item_id: i64) -> PisangResult<Item> {
    Catalog::new()
        .find_item_by_id(ItemId::new(item_id))
        .await
        .map_err(|error| PisangError::Database(error.into()))?
        .ok_or_else(|| PisangError::ItemNotFound(item_id.to_string()))
}

pub(crate) async fn modifier(modifier_id: i64) -> PisangResult<Modifier> {
    Catalog::new()
        .find_modifier_by_id(ModifierId::new(modifier_id))
        .await
        .map_err(|error| PisangError::Database(error.into()))?
        .ok_or(PisangError::ModifierNotFound(modifier_id))
}
