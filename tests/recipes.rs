//! Integration tests for recipes.

mod common;

use laravel::Application;

use nanasmadu_laravel::{Catalog, NewItem, NewModifier, NewModifierGroup, NewProduct, NewVariant, StockMode};
use pisangambon_laravel::{NewModifierEffect, NewRecipe, NewRecipeLine, PisangError, Recipes};

async fn item(key: &str, unit: &str) -> i64 {
    Catalog::new()
        .create_item(NewItem::product(key, key, unit))
        .await
        .expect("item")
        .id
}

fn recipes() -> Recipes {
    Recipes::new()
}

#[laravel::test(app = common::create)]
async fn creates_versions_and_activates_one(_app: Application) -> laravel::Result<()> {
    let product = item("latte", "pcs").await;
    let milk = item("milk", "ml").await;

    let first = recipes()
        .create_version(
            NewRecipe::new("latte-v1", "Latte", product, 1, "pcs").line(NewRecipeLine::new(milk, 150, "ml")),
        )
        .await?;
    let second = recipes()
        .create_version(
            NewRecipe::new("latte-v2", "Latte", product, 1, "pcs").line(NewRecipeLine::new(milk, 160, "ml")),
        )
        .await?;

    assert_eq!(first.version, 1);
    assert_eq!(second.version, 2);
    assert!(!first.active);

    recipes().activate(first.id).await?;
    recipes().activate(second.id).await?;

    let closed = recipes().find(first.id).await?.expect("first");
    let active = recipes().find(second.id).await?.expect("second");

    assert!(!closed.active);
    assert!(closed.effective_to.is_some());
    assert!(active.active);

    let resolved = recipes()
        .resolve(product, None, laravel::now().into())
        .await?
        .expect("active recipe");

    assert_eq!(resolved.id, second.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn variant_recipe_wins_over_general_recipe(_app: Application) -> laravel::Result<()> {
    let product = item("kopi", "pcs").await;
    let milk = item("milk-v", "ml").await;
    let menu = Catalog::new()
        .create_product(NewProduct::new(product, "Kopi", StockMode::Prepared))
        .await?;
    let variant = Catalog::new()
        .add_variant(NewVariant::new(menu.id, "large", "Large"))
        .await?;

    let general = recipes()
        .create_version(NewRecipe::new("kopi", "Kopi", product, 1, "pcs").line(NewRecipeLine::new(milk, 100, "ml")))
        .await?;
    let specific = recipes()
        .create_version(
            NewRecipe::new("kopi-large", "Kopi Large", product, 1, "pcs")
                .variant(variant.id)
                .line(NewRecipeLine::new(milk, 150, "ml")),
        )
        .await?;

    recipes().activate(general.id).await?;
    recipes().activate(specific.id).await?;

    let at = laravel::now().into();
    assert_eq!(
        recipes()
            .resolve(product, Some(variant.id), at)
            .await?
            .expect("variant")
            .id,
        specific.id
    );
    assert_eq!(
        recipes().resolve(product, None, at).await?.expect("general").id,
        general.id
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_invalid_yield_and_waste(_app: Application) -> laravel::Result<()> {
    let product = item("teh", "pcs").await;
    let water = item("water", "ml").await;

    assert!(matches!(
        recipes()
            .create_version(
                NewRecipe::new("teh", "Teh", product, 1, "pcs")
                    .yield_bps(0)
                    .line(NewRecipeLine::new(water, 200, "ml")),
            )
            .await
            .unwrap_err(),
        PisangError::InvalidYield(0)
    ));

    assert!(matches!(
        recipes()
            .create_version(
                NewRecipe::new("teh", "Teh", product, 1, "pcs")
                    .line(NewRecipeLine::new(water, 200, "ml").waste_bps(10_001)),
            )
            .await
            .unwrap_err(),
        PisangError::InvalidWaste(10_001)
    ));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn applying_factor_waste_and_yield(_app: Application) -> laravel::Result<()> {
    let product = item("latte-x", "pcs").await;
    let espresso = item("espresso", "ml").await;
    let milk = item("milk-x", "ml").await;
    let cup = item("cup", "pcs").await;

    let recipe = recipes()
        .create_version(
            NewRecipe::new("latte-x", "Latte", product, 1, "pcs")
                .line(NewRecipeLine::new(espresso, 30, "ml"))
                .line(NewRecipeLine::new(milk, 150, "ml").waste_bps(500))
                .line(NewRecipeLine::new(cup, 1, "pcs")),
        )
        .await?;
    recipes().activate(recipe.id).await?;

    let explosion = recipes().explode(recipe.id, 2, &[], false).await?;

    let quantity = |key: &str| {
        explosion
            .lines
            .iter()
            .find(|line| line.item_key == key)
            .map(|line| line.quantity)
            .unwrap_or_default()
    };

    assert_eq!(quantity("espresso"), 60);
    assert_eq!(quantity("milk-x"), 315);
    assert_eq!(quantity("cup"), 2);
    assert!(explosion.warnings.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn applies_modifier_effects(_app: Application) -> laravel::Result<()> {
    let product = item("latte-m", "pcs").await;
    let espresso = item("espresso-m", "ml").await;

    let group = Catalog::new()
        .create_modifier_group(NewModifierGroup::new("shot", "Shot"))
        .await?;
    let extra = Catalog::new()
        .add_modifier(NewModifier::new(group.id, "extra", "Extra Shot", 5_000, "IDR"))
        .await?;

    let recipe = recipes()
        .create_version(
            NewRecipe::new("latte-m", "Latte", product, 1, "pcs")
                .line(NewRecipeLine::new(espresso, 30, "ml"))
                .effect(NewModifierEffect::new(extra.id, espresso, 30, "ml")),
        )
        .await?;
    recipes().activate(recipe.id).await?;

    let explosion = recipes().explode(recipe.id, 2, &[extra.id], false).await?;

    assert_eq!(explosion.lines[0].quantity, 90);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn expands_subrecipes_to_base_units(_app: Application) -> laravel::Result<()> {
    let drink = item("drink", "pcs").await;
    let sauce = item("sauce", "g").await;
    let sugar = item("sugar", "g").await;

    let sauce_recipe = recipes()
        .create_version(NewRecipe::new("sauce", "Sauce", sauce, 100, "g").line(NewRecipeLine::new(sugar, 50, "g")))
        .await?;
    recipes().activate(sauce_recipe.id).await?;

    let drink_recipe = recipes()
        .create_version(NewRecipe::new("drink", "Drink", drink, 1, "pcs").line(NewRecipeLine::new(sauce, 10, "g")))
        .await?;
    recipes().activate(drink_recipe.id).await?;

    let explosion = recipes().explode(drink_recipe.id, 1, &[], true).await?;

    assert_eq!(explosion.lines.len(), 1);
    assert_eq!(explosion.lines[0].item_key, "sugar");
    assert_eq!(explosion.lines[0].quantity, 5);
    assert_eq!(explosion.lines[0].unit, "g");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_recipe_cycle(_app: Application) -> laravel::Result<()> {
    let left = item("left", "pcs").await;
    let right = item("right", "pcs").await;

    let left_recipe = recipes()
        .create_version(NewRecipe::new("left", "Left", left, 1, "pcs").line(NewRecipeLine::new(right, 1, "pcs")))
        .await?;
    let right_recipe = recipes()
        .create_version(NewRecipe::new("right", "Right", right, 1, "pcs").line(NewRecipeLine::new(left, 1, "pcs")))
        .await?;

    recipes().activate(left_recipe.id).await?;
    recipes().activate(right_recipe.id).await?;

    let error = recipes().explode(left_recipe.id, 1, &[], true).await.unwrap_err();

    assert!(matches!(error, PisangError::RecipeCycle(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_negative_result(_app: Application) -> laravel::Result<()> {
    let product = item("small", "pcs").await;
    let espresso = item("espresso-n", "ml").await;

    let group = Catalog::new()
        .create_modifier_group(NewModifierGroup::new("less", "Less"))
        .await?;
    let less = Catalog::new()
        .add_modifier(NewModifier::new(group.id, "less", "Less", 0, "IDR"))
        .await?;

    let recipe = recipes()
        .create_version(
            NewRecipe::new("small", "Small", product, 1, "pcs")
                .line(NewRecipeLine::new(espresso, 10, "ml"))
                .effect(NewModifierEffect::new(less.id, espresso, -20, "ml")),
        )
        .await?;
    recipes().activate(recipe.id).await?;

    let error = recipes().explode(recipe.id, 1, &[less.id], false).await.unwrap_err();

    assert!(matches!(error, PisangError::NegativeExplosion { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn duplicate_keys_are_rejected(_app: Application) -> laravel::Result<()> {
    let product = item("dup", "pcs").await;
    let water = item("water-d", "ml").await;

    recipes()
        .create_version(NewRecipe::new("dup", "Dup", product, 1, "pcs").line(NewRecipeLine::new(water, 200, "ml")))
        .await?;

    let error = recipes()
        .create_version(NewRecipe::new("dup", "Dup", product, 1, "pcs").line(NewRecipeLine::new(water, 200, "ml")))
        .await
        .unwrap_err();

    assert!(matches!(error, PisangError::DuplicateKey { .. }));

    Ok(())
}
