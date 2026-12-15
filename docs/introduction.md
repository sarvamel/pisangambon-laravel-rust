# Introduction

`pisangambon-laravel` stores versioned recipes for [Laravel for
Rust](https://crates.io/crates/laravel-rust), their ingredient lines, and the effects a modifier
has on those lines, then explodes a recipe into ingredient totals in each item's base unit.

Package `pisangambon-laravel` `0.1.8`, commit `5e41fba`, Rust `1.99`, analyzed `2026-12-14`.

## Who this is for

Use the package when a point-of-sale or production application must answer "what does one order
of this product consume?" and the answer has to be reproducible from stored data. The reader is
expected to know Rust and the [`laravel-rust`](https://crates.io/crates/laravel-rust) `0.3.0`
application builder.

## The model

- `Recipe`: one version of a recipe for a product item and an optional variant, stored in
  `pisangambon_recipes` (`src/models/recipe.rs:5-38`).
- `RecipeLine`: one ingredient or preparation step, stored in `pisangambon_recipe_lines`
  (`src/models/recipe_line.rs:26-46`).
- `ModifierEffect`: a quantity change on an item, triggered by a modifier, stored in
  `pisangambon_modifier_effects` (`src/models/modifier_effect.rs:4-18`).
- `Stage`: `Prep` or `Final`, the stage that consumes a line
  (`src/models/recipe_line.rs:6-23`).
- `Recipes`: `create_version`, `activate`, `find`, `find_by_key`, `lines`, `effects`, `resolve`,
  `require`, `explode`, and three typed-ID helpers (`src/services/recipes/mod.rs:8-17`).
- `NewRecipe`, `NewRecipeLine`, `NewModifierEffect`: input builders (`src/support/types/mod.rs:7-11`).
- `Explosion`, `ExplosionLine`: the result of `explode` (`src/support/types/explosion.rs:3-11`,
  `src/support/types/explosion_line.rs:1-12`).
- `PisangError`: the single error type (`src/error.rs:4-93`).
- `PisangambonServiceProvider`: registers the package migrations (`src/provider.rs:6-15`).

The package owns no catalog data. Items, modifiers, and unit codes come from the sibling
packages:

- `nanasmadu-laravel` `0.1.2` for items and modifiers (`Cargo.toml:45`).
- `sawomatang-laravel` `0.1.0` for unit conversion (`Cargo.toml:46`).

Recipes store numeric IDs and never copy a catalog row
(`src/services/recipes/create_version.rs:179-193`). The dependency direction is one way: this
package knows `nanasmadu-laravel` and `sawomatang-laravel`; neither sibling mentions this package.

## The rules

| Rule | Behavior | Source |
| --- | --- | --- |
| Keys are unique and stable | Trimmed, lowercased, 1–191 bytes, no whitespace, ASCII alphanumeric or `-_.:` | `src/support/normalize_key.rs:3-15` |
| Versions increase per product and variant | One more than the highest existing version for the same `product_item_id` and `variant_id` | `src/services/recipes/create_version.rs:71-79` |
| New versions start inactive | `create_version` writes `active = false` | `src/services/recipes/create_version.rs:91` |
| One active version per product and variant | `activate` closes the previous active version and clears `effective_to` on the target | `src/services/recipes/create_version.rs:141-155` |
| Resolution prefers a specific variant | A variant recipe beats a general one; then later `effective_from`, then higher `version` | `src/services/recipes/resolve.rs:47-64` |
| Every total is in a base unit | Each line is converted to the item's base unit through `sawomatang` | `src/services/recipes/explode.rs:135-139` |
| Sub-recipes stop at eight levels | A repeated recipe returns `RecipeCycle`; nesting more than eight levels below the root returns `TooDeep` | `src/services/recipes/explode.rs:92-112`, `src/services/recipes/explode.rs:141-178` |
| A negative total is rejected | `NegativeExplosion` names the item | `src/services/recipes/explode.rs:59-61` |
| Catalog IDs must exist | Items and modifiers are resolved at create time | `src/services/recipes/create_version.rs:59-69` |

Quantities are `i64` integers. There is no stock, purchasing, sales, or cost data in this
package.

## First call

```rust,no_run
use pisangambon_laravel::{NewRecipe, NewRecipeLine, PisangResult, Recipes};

async fn latte(product: i64, milk: i64) -> PisangResult<()> {
    let recipes = Recipes::new();
    let recipe = recipes
        .create_version(
            NewRecipe::new("latte", "Latte", product, 1, "pcs")
                .line(NewRecipeLine::new(milk, 150, "ml")),
        )
        .await?;

    recipes.activate(recipe.id).await?;

    let explosion = recipes.explode(recipe.id, 2, &[], false).await?;
    assert_eq!(explosion.lines[0].quantity, 300);

    Ok(())
}
```

The example assumes the item IDs exist in the nanasmadu catalog and the migration ran. See
[Installation](installation.md) for the setup and [Usage](usage.md) for the task recipes.

## When not to use it

- The application needs to price a recipe. This package counts quantities, not money.
- The application needs inventory movements. Recipes describe requirements; they do not reserve
  or deduct stock.
- The application needs to edit recipes inline in a UI. There is no partial update method; every
  change is a new version.
- The application needs per-customer pricing or availability. Neither concept exists here.
- The application needs an ingredient catalog. That belongs to `nanasmadu-laravel`.

## Sources

- `src/lib.rs:1-52` — crate documentation, modules, re-exports.
- `src/models/*.rs` — the three tables.
- `src/services/recipes/*.rs` — every operation.
- `src/support/*.rs` — normalization, arithmetic, conversion, input types.
- `src/integration.rs:1-49` — typed-ID surface for consumer packages.
- `src/error.rs:1-93` — error contract.
- `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:1-62` — schema.
- `tests/recipes.rs:23-292`, `tests/integration.rs:20-58` — behavior evidence.
