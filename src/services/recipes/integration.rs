use crate::error::PisangResult;
use crate::integration::{HasRecipe, RecipeId};
use crate::models::Recipe;

use super::Recipes;

impl Recipes {
    /// Finds a recipe version by typed ID.
    pub async fn find_by_id(&self, id: RecipeId) -> PisangResult<Option<Recipe>> {
        self.find(id.get()).await
    }

    /// Looks up the recipe version a consumer model refers to.
    pub async fn recipe_for(&self, owner: &impl HasRecipe) -> PisangResult<Option<Recipe>> {
        match owner.recipe_id() {
            Some(id) => self.find_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Loads several recipe versions in one query.
    pub async fn recipes_by_ids(&self, ids: &[RecipeId]) -> PisangResult<Vec<Recipe>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Recipe::query()
            .filter(Recipe::id.is_in(raw))
            .order_by(Recipe::id)
            .get()
            .await?)
    }
}
