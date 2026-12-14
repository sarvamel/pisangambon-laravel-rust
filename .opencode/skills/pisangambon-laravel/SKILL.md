---
name: pisangambon-laravel
description: Use when adding versioned recipes to a Laravel for Rust application with pisangambon-laravel 0.1.2: store ingredient lines and modifier effects, activate one version per product and variant, resolve the active version, or explode a recipe into base-unit ingredient totals.
---

# pisangambon-laravel usage

Package `pisangambon-laravel` `0.1.2` (commit `5e41fba`), Rust `1.99`, analyzed `2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application must store recipes and compute the
ingredients an order consumes. The package supplies `Recipe`, `RecipeLine`, `ModifierEffect`,
`Stage`, `Recipes`, `NewRecipe`, `NewRecipeLine`, `NewModifierEffect`, `Explosion`,
`ExplosionLine`, `RecipeActivated`, `RecipeId`, `HasRecipe`, `recipe_column`, and `PisangError`.

Do not use it for pricing, stock movements, purchasing, or recipe editing in place. Every change
is a new version.

## 2. Fast path

1. Install `pisangambon-laravel = "0.1"` with `nanasmadu-laravel = "0.1"` and
   `sawomatang-laravel = "0.1"`; keep `laravel-rust = "0.3.0"` in the application.
2. Register `SawomatangServiceProvider`, `NanasmaduServiceProvider`, then
   `PisangambonServiceProvider` (`tests/common/mod.rs:9-17`).
3. Create a version with `NewRecipe::new(key, name, product, output, unit)` plus `.line(...)` and
   `.effect(...)`, then call `Recipes::new().create_version(input)`
   (`src/services/recipes/create_version.rs:17`).
4. Activate it with `activate(recipe.id)` (`src/services/recipes/create_version.rs:131`).
5. Explode it with `explode(recipe_id, quantity, &modifier_ids, expand_subrecipes)`
   (`src/services/recipes/explode.rs:18`).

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

## 3. Non-negotiable rules

- Keys are unique, trimmed, lowercased, 1–191 bytes, no whitespace, ASCII alphanumeric or `-_.:`
  (`src/support/normalize_key.rs:3-15`).
- Versions are one more than the highest for the same product and variant; the migration has no
  unique index on that triple (`src/services/recipes/create_version.rs:71-79`).
- New versions start `active = false` (`src/services/recipes/create_version.rs:91`).
- `activate` closes the previous active version for the same product and variant
  (`src/services/recipes/create_version.rs:141-149`).
- Resolution prefers a specific variant over a general recipe, then later `effective_from`, then
  higher `version` (`src/services/recipes/resolve.rs:61-64`).
- Every exploded total is converted to the item's base unit through sawomatang
  (`src/services/recipes/explode.rs:135-139`).
- Effects apply only to the recipe being exploded, never to sub-recipes
  (`src/services/recipes/explode.rs:155-166`).
- Sub-recipes stop at eight levels; a repeat returns `RecipeCycle`, and nesting more than eight
  levels below the root returns `TooDeep`
  (`src/services/recipes/explode.rs:92-112`, `src/services/recipes/explode.rs:149-151`).
- Item and modifier IDs must exist in nanasmadu at create time
  (`src/services/recipes/create_version.rs:59-69`).
- Keep `laravel-rust` at `0.3.0`; the manifest requires it (`Cargo.toml:42`).

## 4. Footguns

- **No update method:** a correction is a new version; editing a row would break `resolve`'s
  history (`src/services/recipes/mod.rs:8-17`).
- **Activation ignores `effective_from`:** a future-dated version becomes active but `resolve`
  skips it until that time (`src/services/recipes/create_version.rs:151-155`,
  `src/services/recipes/resolve.rs:55`).
- **Version race:** two concurrent creates can compute the same version because no unique index
  covers it (`src/services/recipes/create_version.rs:71-79`).
- **Duplicate-key race:** a concurrent duplicate returns `Database`, not `DuplicateKey`, because
  the unique index is the final guard (`src/services/recipes/create_version.rs:53-57`).
- **`explode` ignores `active`:** it loads by ID, so an inactive version explodes
  (`src/services/recipes/explode.rs:31-35`).
- **`stage` and `optional` are inert:** they are stored but every line is exploded
  (`src/services/recipes/explode.rs:128-134`).
- **Sub-recipe lookup is general:** it always passes `variant_id = None`
  (`src/services/recipes/explode.rs:142`).
- **Zero sub-quantity drops the line silently** (`src/services/recipes/explode.rs:170`).
- **Unit mismatch on a sub-recipe is a warning, not an error**
  (`src/services/recipes/explode.rs:171-177`).
- **Negative effect totals fail late:** the check runs after all lines and effects
  (`src/services/recipes/explode.rs:59-61`).

## 5. Reference map

| Need | Read |
| --- | --- |
| Signatures, returns, failures | [references/api.md](references/api.md) |
| Task recipes | [references/recipes.md](references/recipes.md) |
| Errors and integration pitfalls | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Schema, lifecycle, concurrency | [references/internals.md](references/internals.md) |
| Versions, drivers, features | [references/compatibility.md](references/compatibility.md) |
| Coverage, drift, probes | [references/evidence.md](references/evidence.md) |
| Canonical docs | [../../../docs/introduction.md](../../../docs/introduction.md), [../../../docs/usage.md](../../../docs/usage.md) |

## 6. Verification

Run from the package root:

```sh
cargo test -p pisangambon-laravel --all-targets --features sqlite
cargo test -p pisangambon-laravel --doc --features sqlite
```

Expected at `0.1.2`: 9 recipe tests, 1 integration test, and 2 doctests pass. For an application
integration, assert a known behavior rather than a count: a recipe with a 150 ml line, output
quantity 1, and 500 bps waste returns 315 ml for two outputs
(`tests/recipes.rs:136-169`).
