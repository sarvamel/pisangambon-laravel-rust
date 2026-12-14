# Usage

Each section solves one task with `pisangambon-laravel` `0.1.2`. The examples assume the three
providers are registered and the migrations ran.

## Create a recipe version

`NewRecipe::new(key, name, product_item_id, output_quantity, output_unit)` sets
`output_item_id` to the product item, `yield_bps` to `10_000`, and no lines
(`src/support/types/new_recipe.rs:32-54`). Add lines and effects with the chained builders.

```rust,no_run
use pisangambon_laravel::{NewModifierEffect, NewRecipe, NewRecipeLine, PisangResult, Recipe, Recipes};

async fn create_latte(product: i64, milk: i64, espresso: i64, shot: i64) -> PisangResult<Recipe> {
    Recipes::new()
        .create_version(
            NewRecipe::new("latte", "Latte", product, 1, "pcs")
                .line(NewRecipeLine::new(espresso, 30, "ml"))
                .line(NewRecipeLine::new(milk, 150, "ml").waste_bps(500))
                .effect(NewModifierEffect::new(shot, espresso, 30, "ml")),
        )
        .await
}
```

The call validates the input first, then runs one transaction that checks the key, resolves every
item and modifier through `nanasmadu`, computes the version, and inserts the recipe, its lines,
and its effects (`src/services/recipes/create_version.rs:17-127`). A failure rolls the whole
version back.

## Know which inputs are rejected

| Input | Rule | Failure | Source |
| --- | --- | --- | --- |
| `key` | 1–191 bytes after trim and lowercasing; no whitespace; ASCII alphanumeric or `-_.:` | `InvalidKey` | `src/support/normalize_key.rs:3-15` |
| `name` | 1–255 bytes after trim | `InvalidName` | `src/support/normalize_name.rs:3-9` |
| `output_unit`, line units, effect units | Must exist in the standard sawomatang registry | `InvalidUnit` | `src/support/unit_code.rs:5-11` |
| `output_quantity` | Greater than zero | `InvalidOutputQuantity` | `src/services/recipes/create_version.rs:22-26` |
| `yield_bps` | 1 to 10,000 | `InvalidYield` | `src/services/recipes/create_version.rs:28-30` |
| Lines | At least one; each quantity positive; each `waste_bps` from 0 to 10,000 | `InvalidLineQuantity`, `InvalidWaste` | `src/services/recipes/create_version.rs:32-46` |
| Item IDs | Must resolve in nanasmadu | `ItemNotFound` | `src/services/recipes/create_version.rs:59-64` |
| Modifier IDs | Must resolve in nanasmadu | `ModifierNotFound` | `src/services/recipes/create_version.rs:66-69` |
| Key uniqueness | Checked inside the transaction | `DuplicateKey` | `src/services/recipes/create_version.rs:53-57` |

Effect quantities are not validated for sign; a negative delta is legal and is applied during
`explode` (`src/support/types/new_modifier_effect.rs:3-24`).

## Activate a version

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, Recipes};

async fn activate(recipe_id: i64) -> PisangResult<Recipe> {
    Recipes::new().activate(recipe_id).await
}
```

`activate` runs one transaction: it closes every other active version for the same product and
variant with `effective_to = now`, sets the target active with `effective_to = null`, and returns a
fresh read (`src/services/recipes/create_version.rs:131-176`). It then dispatches
`RecipeActivated` (`src/services/recipes/create_version.rs:167-173`).

Activation does not look at `effective_from`. A version dated in the future becomes active, but
`resolve` skips it until its start time (`src/services/recipes/resolve.rs:55`).

## Resolve the version that applies now

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, Recipes};

async fn current(product: i64, variant: Option<i64>) -> PisangResult<Option<Recipe>> {
    Recipes::new().resolve(product, variant, laravel::now().into()).await
}
```

`resolve` keeps active versions whose `effective_from <= at` and whose `effective_to` is null or
later than `at`. A variant request accepts the specific variant plus the general recipe; a
request without a variant accepts only the general recipe. It then takes the maximum of
`(variant is specific, effective_from, version)` (`src/services/recipes/resolve.rs:41-64`).

`require` returns the same row or `RecipeNotFound(product_item_id)`
(`src/services/recipes/resolve.rs:67-71`).

## Find and list

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, RecipeLine, Recipes};

async fn inspect(key: &str) -> PisangResult<Option<(Recipe, Vec<RecipeLine>)>> {
    let recipes = Recipes::new();
    let Some(recipe) = recipes.find_by_key(key).await? else {
        return Ok(None);
    };
    let lines = recipes.lines(recipe.id).await?;
    Ok(Some((recipe, lines)))
}
```

`find` and `find_by_key` return `Ok(None)` for a missing row. `find_by_key` normalizes the key
first, so a malformed key returns `InvalidKey` (`src/services/recipes/resolve.rs:11-20`). `lines`
and `effects` order by primary key (`src/services/recipes/resolve.rs:23-38`).

## Explode a recipe

```rust,no_run
use pisangambon_laravel::{Explosion, PisangResult, Recipes};

async fn requirements(recipe_id: i64, quantity: i64) -> PisangResult<Explosion> {
    Recipes::new().explode(recipe_id, quantity, &[], true).await
}
```

For each line (`src/services/recipes/explode.rs:135-139`):

```text
scaled   = line.quantity * output_quantity / recipe.output_quantity
wasted   = scaled * (10_000 + waste_bps) / 10_000
yielded  = wasted * 10_000 / yield_bps
total    = convert(yielded, line.unit, item.base_unit)
```

`mul_div` computes in `i128`, rounds half away from zero, and returns `Overflow` when the result
does not fit `i64` (`src/support/mul_div.rs:4-29`). `convert` uses the sawomatang standard
registry with `Rounding::HalfUp`; a dimension mismatch becomes `DimensionMismatch`, an unknown
unit becomes `InvalidUnit`, and any other sawomatang error becomes `Overflow`
(`src/support/convert.rs:7-22`).

The result has one line per item, ordered by `item_key`, and a `warnings` list for non-fatal
conditions (`src/services/recipes/explode.rs:56-75`).

`explode` does not require the recipe to be active; it loads by ID
(`src/services/recipes/explode.rs:31-35`).

## Apply modifier effects

Pass the selected modifier IDs as the third argument. For the recipe being exploded, every
effect whose `modifier_id` is in the list is converted to the item's base unit and added to the
totals (`src/services/recipes/explode.rs:189-214`).

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipes};

async fn with_extra_shot(recipe_id: i64, shot_modifier: i64) -> PisangResult<i64> {
    let explosion = Recipes::new()
        .explode(recipe_id, 2, &[shot_modifier], false)
        .await?;

    Ok(explosion.lines[0].quantity)
}
```

The test fixture shows the arithmetic: a base line of 30 ml, two outputs, plus a 30 ml effect
returns 90 ml (`tests/recipes.rs:172-197`).

Effects are not applied to sub-recipes: the recursive call passes an empty modifier list
(`src/services/recipes/explode.rs:155-166`). A delta may be negative; the total is checked once at
the end, and a negative total returns `NegativeExplosion` with the item ID
(`src/services/recipes/explode.rs:59-61`).

## Expand sub-recipes

With `expand_subrecipes = true`, a line whose item has an active general recipe is replaced by
that recipe, scaled to the line's base quantity (`src/services/recipes/explode.rs:141-178`):

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipes};

async fn with_subrecipes(recipe_id: i64) -> PisangResult<usize> {
    let explosion = Recipes::new().explode(recipe_id, 1, &[], true).await?;
    Ok(explosion.lines.len())
}
```

The test fixture creates a sauce recipe that outputs 100 g from 50 g sugar, then a drink line of
10 g sauce; exploding the drink returns 5 g sugar and nothing else
(`tests/recipes.rs:200-223`).

The recursion has four rules:

- Sub-recipes always resolve with `variant_id = None` (`src/services/recipes/explode.rs:142`).
- A recipe already on the current path returns `RecipeCycle` (`src/services/recipes/explode.rs:92-93`,
  `src/services/recipes/explode.rs:145-147`).
- A sub-recipe nested past eight levels returns `TooDeep` (`src/services/recipes/explode.rs:149-151`).
- A unit mismatch leaves the item as a raw ingredient and adds a warning; a base quantity that
  converts to zero drops the line (`src/services/recipes/explode.rs:153-177`).

## Refer to a recipe from a consumer table

```rust,no_run
use laravel::db::schema::Blueprint;
use pisangambon_laravel::recipe_column;

fn batches(table: &mut Blueprint) {
    table.id();
    recipe_column(table);
    table.timestamps();
}
```

The fragment adds a nullable `recipe_id` big integer and an index; it adds no foreign key
(`src/integration.rs:45-49`). The package knows no consumer table, so the reference stays
untyped in the database.

For typed lookups, implement `HasRecipe` on the consumer model and call the helpers:

```rust,no_run
use pisangambon_laravel::{HasRecipe, PisangResult, Recipe, RecipeId, Recipes};

struct Batch {
    recipe_id: Option<i64>,
}

impl HasRecipe for Batch {
    fn recipe_id(&self) -> Option<RecipeId> {
        self.recipe_id.map(RecipeId::new)
    }
}

async fn recipe_of(batch: &Batch) -> PisangResult<Option<Recipe>> {
    Recipes::new().recipe_for(batch).await
}
```

`RecipeId` wraps `i64`; `find_by_id`, `recipe_for`, and `recipes_by_ids` accept it, and
`recipes_by_ids` returns an empty vector for an empty slice and orders by ID
(`src/integration.rs:11-43`, `src/services/recipes/integration.rs:7-35`).

## Handle a failure

```rust,no_run
use pisangambon_laravel::PisangError;

fn classify(error: PisangError) -> &'static str {
    match error {
        PisangError::DuplicateKey { .. } => "the key exists",
        PisangError::ItemNotFound(_) => "create the catalog item",
        PisangError::NegativeExplosion { .. } => "reduce the negative effect",
        _ => "see docs/errors.md",
    }
}
```

`PisangError` has no `PartialEq`; match on the variant
(`src/error.rs:4-93`). Inside a transaction, `unpack` preserves a domain error that travelled
through `laravel::Error` instead of turning it into `Database`
(`src/services/recipes/mod.rs:19-24`).

## Know what is stored but not used

`RecipeLine` has `stage` and `optional` fields, and `NewRecipeLine` can set both
(`src/models/recipe_line.rs:38-45`, `src/support/types/new_recipe_line.rs:33-49`). `explode` reads
every line regardless of stage or optional flag (`src/services/recipes/explode.rs:128-134`). Treat
them as descriptive data for a future consumer, not as explosion filters.

## Sources

- `src/services/recipes/create_version.rs:1-193` — create and activate.
- `src/services/recipes/resolve.rs:1-72` — find, list, resolve, require.
- `src/services/recipes/explode.rs:1-218` — explosion and sub-recipes.
- `src/support/*.rs` — normalization, arithmetic, conversion, builders.
- `src/integration.rs:1-49` — consumer surface.
- `tests/recipes.rs:23-292`, `tests/integration.rs:20-58` — verified behavior.
