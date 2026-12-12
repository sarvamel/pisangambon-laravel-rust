//! Contract test for the consumer integration surface.

mod common;

use laravel::Application;

use nanasmadu_laravel::{Catalog, NewItem};
use pisangambon_laravel::{HasRecipe, NewRecipe, NewRecipeLine, RECIPE_COLUMN, RECIPE_TABLE, RecipeId, Recipes};

struct ConsumerBatch {
    recipe_id: Option<i64>,
}

impl HasRecipe for ConsumerBatch {
    fn recipe_id(&self) -> Option<RecipeId> {
        self.recipe_id.map(RecipeId::new)
    }
}

#[laravel::test(app = common::create)]
async fn resolves_a_recipe_through_the_consumer_trait(_app: Application) -> laravel::Result<()> {
    let product = Catalog::new()
        .create_item(NewItem::product("latte", "Latte", "pcs"))
        .await?;
    let milk = Catalog::new()
        .create_item(NewItem::product("milk", "Milk", "ml"))
        .await?;
    let recipe = Recipes::new()
        .create_version(
            NewRecipe::new("latte", "Latte", product.id, 1, "pcs").line(NewRecipeLine::new(milk.id, 150, "ml")),
        )
        .await?;

    let batch = ConsumerBatch {
        recipe_id: Some(recipe.id),
    };

    assert_eq!(
        Recipes::new().recipe_for(&batch).await?.expect("recipe for owner").id,
        recipe.id
    );
    assert_eq!(
        Recipes::new()
            .find_by_id(RecipeId::new(recipe.id))
            .await?
            .expect("recipe by typed ID")
            .id,
        recipe.id
    );
    assert_eq!(
        Recipes::new().recipes_by_ids(&[RecipeId::new(recipe.id)]).await?.len(),
        1
    );
    assert_eq!(RECIPE_TABLE, "pisangambon_recipes");
    assert_eq!(RECIPE_COLUMN, "recipe_id");

    Ok(())
}
