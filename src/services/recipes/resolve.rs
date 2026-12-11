use laravel::time::Timestamp;

use crate::error::{PisangError, PisangResult};
use crate::models::{ModifierEffect, Recipe, RecipeLine};
use crate::support::normalize_key;

use super::Recipes;

impl Recipes {
    /// Finds a recipe by ID.
    pub async fn find(&self, recipe_id: i64) -> PisangResult<Option<Recipe>> {
        Ok(Recipe::query().filter(Recipe::id.eq(recipe_id)).first().await?)
    }

    /// Finds a recipe by key.
    pub async fn find_by_key(&self, key: &str) -> PisangResult<Option<Recipe>> {
        let key = normalize_key(key)?;

        Ok(Recipe::query().filter(Recipe::key.eq(key.as_str())).first().await?)
    }

    /// Lists the lines of a recipe.
    pub async fn lines(&self, recipe_id: i64) -> PisangResult<Vec<RecipeLine>> {
        Ok(RecipeLine::query()
            .filter(RecipeLine::recipe_id.eq(recipe_id))
            .order_by(RecipeLine::id)
            .get()
            .await?)
    }

    /// Lists the modifier effects of a recipe.
    pub async fn effects(&self, recipe_id: i64) -> PisangResult<Vec<ModifierEffect>> {
        Ok(ModifierEffect::query()
            .filter(ModifierEffect::recipe_id.eq(recipe_id))
            .order_by(ModifierEffect::id)
            .get()
            .await?)
    }

    /// Resolves the active recipe for a product item, optionally for a variant.
    pub async fn resolve(
        &self,
        product_item_id: i64,
        variant_id: Option<i64>,
        at: Timestamp,
    ) -> PisangResult<Option<Recipe>> {
        let variants = match variant_id {
            Some(variant_id) => Recipe::variant_id.is_null() | Recipe::variant_id.eq(variant_id),
            None => Recipe::variant_id.is_null(),
        };

        let recipes = Recipe::query()
            .filter(Recipe::product_item_id.eq(product_item_id))
            .filter(Recipe::active.eq(true))
            .filter(Recipe::effective_from.le(at))
            .filter(Recipe::effective_to.is_null() | Recipe::effective_to.gt(at))
            .filter(variants)
            .get()
            .await?;

        Ok(recipes
            .into_iter()
            .max_by_key(|recipe| (recipe.variant_id.is_some(), recipe.effective_from, recipe.version)))
    }

    /// Returns [`PisangError::RecipeNotFound`] when no active recipe matches.
    pub async fn require(&self, product_item_id: i64, variant_id: Option<i64>, at: Timestamp) -> PisangResult<Recipe> {
        self.resolve(product_item_id, variant_id, at)
            .await?
            .ok_or(PisangError::RecipeNotFound(product_item_id))
    }
}
