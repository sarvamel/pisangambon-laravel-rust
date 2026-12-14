# Recipes

Scope: complete tasks with `pisangambon-laravel`. Version: `0.1.2` (`5e41fba`). Mirrors:
`docs/usage.md`.

## Create and activate a version

```rust,no_run
use pisangambon_laravel::{NewRecipe, NewRecipeLine, PisangResult, Recipe, Recipes};

async fn latte(product: i64, milk: i64) -> PisangResult<Recipe> {
    let recipes = Recipes::new();
    let recipe = recipes
        .create_version(
            NewRecipe::new("latte", "Latte", product, 1, "pcs")
                .line(NewRecipeLine::new(milk, 150, "ml")),
        )
        .await?;

    recipes.activate(recipe.id).await
}
```

`create_version` writes `active = false`; `activate` closes the previous active version for the
same product and variant (`src/services/recipes/create_version.rs:91`,
`src/services/recipes/create_version.rs:141-155`).

## Create a variant-specific version

```rust,no_run
use pisangambon_laravel::{NewRecipe, NewRecipeLine, PisangResult, Recipe, Recipes};

async fn large_latte(product: i64, variant: i64, milk: i64) -> PisangResult<Recipe> {
    Recipes::new()
        .create_version(
            NewRecipe::new("latte-large", "Large Latte", product, 1, "pcs")
                .variant(variant)
                .line(NewRecipeLine::new(milk, 240, "ml")),
        )
        .await
}
```

A variant recipe and a general recipe for the same product are both valid; `resolve` prefers the
variant when one is requested (`src/services/recipes/resolve.rs:47-64`).

## Set yield and line waste

```rust,no_run
use pisangambon_laravel::{NewRecipe, NewRecipeLine, PisangResult, Recipe, Recipes};

async fn espresso(product: i64, beans: i64) -> PisangResult<Recipe> {
    Recipes::new()
        .create_version(
            NewRecipe::new("espresso", "Espresso", product, 1, "pcs")
                .yield_bps(9_500)
                .line(NewRecipeLine::new(beans, 18, "g").waste_bps(500)),
        )
        .await
}
```

`yield_bps` is 1–10,000 for the whole batch; `waste_bps` is 0–10,000 per line
(`src/services/recipes/create_version.rs:28-46`). Waste is applied before the recipe yield
(`src/services/recipes/explode.rs:135-137`).

## Create a production batch

```rust,no_run
use pisangambon_laravel::{NewRecipe, NewRecipeLine, PisangResult, Recipe, Recipes};

async fn sauce_batch(sauce: i64, sugar: i64, water: i64) -> PisangResult<Recipe> {
    Recipes::new()
        .create_version(
            NewRecipe::new("sauce-batch", "Sauce Batch", sauce, 100, "g")
                .line(NewRecipeLine::new(sugar, 50, "g"))
                .line(NewRecipeLine::new(water, 60, "ml")),
        )
        .await
}
```

The output unit must belong to the standard sawomatang registry; the batch output quantity must
be positive (`src/services/recipes/create_version.rs:20-26`, `src/support/unit_code.rs:5-11`).

## Resolve the active version

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, Recipes};

async fn current(product: i64, variant: Option<i64>) -> PisangResult<Option<Recipe>> {
    Recipes::new().resolve(product, variant, laravel::now().into()).await
}
```

`resolve` filters `active = true`, `effective_from <= at`, and `effective_to` null or after `at`,
then takes the maximum of `(variant is specific, effective_from, version)`
(`src/services/recipes/resolve.rs:41-64`).

## Require the active version

```rust,no_run
use pisangambon_laravel::{PisangError, PisangResult, Recipe, Recipes};

async fn current_or_fail(product: i64) -> PisangResult<Recipe> {
    match Recipes::new().require(product, None, laravel::now().into()).await {
        Err(PisangError::RecipeNotFound(id)) => {
            eprintln!("activate a version for item {id}");
            Err(PisangError::RecipeNotFound(id))
        }
        other => other,
    }
}
```

`require` is `resolve` plus `RecipeNotFound(product_item_id)`
(`src/services/recipes/resolve.rs:67-71`).

## Find by key

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, Recipes};

async fn by_key(key: &str) -> PisangResult<Option<Recipe>> {
    Recipes::new().find_by_key(key).await
}
```

The key is normalized first, so `" Latte "` becomes `latte` and `"la tte"` returns `InvalidKey`
(`src/services/recipes/resolve.rs:16-20`).

## Explode with factor, waste, and yield

```rust,no_run
use pisangambon_laravel::{Explosion, PisangResult, Recipes};

async fn two_lattes(recipe_id: i64) -> PisangResult<Explosion> {
    Recipes::new().explode(recipe_id, 2, &[], false).await
}
```

For output quantity 2 and a base recipe output of 1, a 30 ml line returns 60 ml and a 150 ml line
with 500 bps waste returns 315 ml (`tests/recipes.rs:136-169`). The result is sorted by item key
(`src/services/recipes/explode.rs:73`).

## Apply a modifier

```rust,no_run
use pisangambon_laravel::{Explosion, PisangResult, Recipes};

async fn extra_shot(recipe_id: i64, modifier_id: i64) -> PisangResult<Explosion> {
    Recipes::new().explode(recipe_id, 2, &[modifier_id], false).await
}
```

An effect of +30 ml on a 30 ml line with two outputs returns 90 ml
(`tests/recipes.rs:172-197`). Effects are selected by ID; effects not listed are ignored
(`src/services/recipes/explode.rs:203-211`).

## Apply several modifiers

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipes};

async fn customised(recipe_id: i64, modifiers: &[i64]) -> PisangResult<usize> {
    let explosion = Recipes::new().explode(recipe_id, 1, modifiers, false).await?;
    Ok(explosion.lines.len())
}
```

The same modifier ID may appear once in the request; the method checks membership, not
multiplicity (`src/services/recipes/explode.rs:204`).

## Expand sub-recipes

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipes};

async fn full_requirements(recipe_id: i64) -> PisangResult<usize> {
    let explosion = Recipes::new().explode(recipe_id, 1, &[], true).await?;
    Ok(explosion.lines.len())
}
```

A drink line of 10 g sauce, where the sauce recipe outputs 100 g from 50 g sugar, returns 5 g
sugar (`tests/recipes.rs:200-223`). A recipe that repeats on the path returns `RecipeCycle`;
nesting more than eight levels below the root returns `TooDeep`
(`src/services/recipes/explode.rs:92-93`, `src/services/recipes/explode.rs:149-151`).

## Handle a duplicate key

```rust,no_run
use pisangambon_laravel::{NewRecipe, NewRecipeLine, PisangError, PisangResult, Recipes};

async fn import(product: i64, milk: i64) -> PisangResult<()> {
    let result = Recipes::new()
        .create_version(
            NewRecipe::new("latte", "Latte", product, 1, "pcs")
                .line(NewRecipeLine::new(milk, 150, "ml")),
        )
        .await;

    match result {
        Err(PisangError::DuplicateKey { key }) => {
            eprintln!("{key} already exists");
            Ok(())
        }
        Err(error) => Err(error),
        Ok(_) => Ok(()),
    }
}
```

`DuplicateKey` reports the normalized key. A concurrent race returns `Database` instead
(`src/services/recipes/create_version.rs:53-57`).

## Refer to a recipe from a consumer table

```rust,no_run
use laravel::db::schema::Blueprint;
use pisangambon_laravel::{recipe_column, RecipeId};

fn batches(table: &mut Blueprint) {
    table.id();
    recipe_column(table);
    table.timestamps();
}

struct Batch {
    recipe_id: Option<i64>,
}

fn typed(batch: &Batch) -> Option<RecipeId> {
    batch.recipe_id.map(RecipeId::new)
}
```

`recipe_column` adds a nullable indexed `recipe_id` and no foreign key
(`src/integration.rs:45-49`). Combine it with `HasRecipe` and `recipe_for` for typed lookups
(`src/integration.rs:39-43`, `src/services/recipes/integration.rs:14`).

## Load several recipes by typed ID

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, RecipeId, Recipes};

async fn load(ids: &[i64]) -> PisangResult<Vec<Recipe>> {
    let typed: Vec<RecipeId> = ids.iter().copied().map(RecipeId::new).collect();
    Recipes::new().recipes_by_ids(&typed).await
}
```

`recipes_by_ids` returns an empty vector for an empty slice and orders by ID
(`src/services/recipes/integration.rs:22-34`).

## Sources

- `docs/usage.md` — canonical recipes.
- `src/services/recipes/*.rs` — every method.
- `src/support/types/*.rs` — builders.
- `tests/recipes.rs:23-292` — verified behavior.
