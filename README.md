# pisangambon-laravel

`pisangambon-laravel` is a Laravel for Rust package that stores versioned recipes, their
ingredient lines, and modifier effects, then explodes a recipe into ingredient totals in base
units.

The crate name is `pisangambon-laravel`; the library name is `pisangambon_laravel`.

## Status

| Field | Value |
| --- | --- |
| Version | `0.1.2` (`Cargo.toml:3`) |
| Runtime | Rust 1.99 or newer, edition 2024 (`Cargo.toml:4-5`) |
| Maintenance | Unknown; the repository states no policy. Latest release is `0.1.2`. |
| License | MIT (`Cargo.toml:7`, `LICENSE.md:1`) |

## What it is

The package owns three tables and one service:

- `Recipe` — one version of a recipe for a product item and an optional variant, mapped to
  `pisangambon_recipes` (`src/models/recipe.rs:5-38`).
- `RecipeLine` — one ingredient or preparation step, mapped to `pisangambon_recipe_lines`
  (`src/models/recipe_line.rs:26-46`).
- `ModifierEffect` — a quantity change on an item, triggered by a modifier, mapped to
  `pisangambon_modifier_effects` (`src/models/modifier_effect.rs:4-18`).
- `Recipes` — `create_version`, `activate`, `find`, `find_by_key`, `lines`, `effects`,
  `resolve`, `require`, `explode`, and the typed-ID helpers (`src/services/recipes/`).
- `NewRecipe`, `NewRecipeLine`, `NewModifierEffect` — input builders (`src/support/types/`).
- `Explosion`, `ExplosionLine` — the result of `explode` (`src/support/types/explosion.rs:3-11`,
  `src/support/types/explosion_line.rs:1-12`).
- `RecipeActivated` — the activation event (`src/events.rs:5-14`).
- `RecipeId`, `HasRecipe`, `recipe_column` — the integration surface for a consumer package
  (`src/integration.rs:11-49`).
- `PisangError` — the single error type (`src/error.rs:4-93`).

The package depends on two sibling packages:

- `nanasmadu-laravel` for the item and modifier catalog; recipes store IDs and never copy the
  catalog (`Cargo.toml:45`, `src/services/recipes/create_version.rs:179-193`).
- `sawomatang-laravel` for unit conversion; every total is converted to the item's base unit
  (`Cargo.toml:46`, `src/support/convert.rs:1-22`).

## The rules

| Rule | Behavior | Source |
| --- | --- | --- |
| Recipe keys are unique and stable | Trimmed, lowercased, 1–191 bytes, no whitespace, only ASCII alphanumeric, `-`, `_`, `.`, `:` | `src/support/normalize_key.rs:3-15` |
| Versions increase per product and variant | The new version is one more than the highest existing version for the same `product_item_id` and `variant_id` | `src/services/recipes/create_version.rs:71-79` |
| New versions start inactive | `create_version` writes `active = false` | `src/services/recipes/create_version.rs:91` |
| Activation closes the previous version | `activate` closes the previous active version for the same product and variant and clears `effective_to` on the new one | `src/services/recipes/create_version.rs:129-176` |
| Resolution prefers the specific variant | A variant recipe beats a general recipe; then the latest `effective_from`, then the highest `version` | `src/services/recipes/resolve.rs:40-64` |
| Explosion converts to base units | Output factor, line waste, recipe yield, then unit conversion through `sawomatang` | `src/services/recipes/explode.rs:134-140` |
| Sub-recipes expand to eight levels | A cycle returns `RecipeCycle`; nesting more than eight levels below the root returns `TooDeep` | `src/services/recipes/explode.rs:141-178` |
| A negative total is rejected | `NegativeExplosion` names the item | `src/services/recipes/explode.rs:59-61` |
| Items and modifiers must exist | Every ID is resolved through the nanasmadu catalog at create time | `src/services/recipes/create_version.rs:59-69` |

Quantities are `i64` integers. There is no stock, purchasing, or order data in this package.
Activation is sequential by contract: two concurrent activations for the same product and variant
can leave two active rows, so serialize activation when that matters (see
[Architecture](docs/architecture.md#concurrency)).

## Install

```toml
[dependencies]
pisangambon-laravel = "0.1"
```

Keep `laravel-rust = "0.3.0"` in the application and choose the database driver there
(`Cargo.toml:42`, `Cargo.toml:50-53`). The test harness registers all three, in this order; do the
same in the application:

```rust
use laravel::Application;
use nanasmadu_laravel::NanasmaduServiceProvider;
use pisangambon_laravel::PisangambonServiceProvider;
use sawomatang_laravel::SawomatangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SawomatangServiceProvider);
        providers.add(NanasmaduServiceProvider);
        providers.add(PisangambonServiceProvider);
    })
    .create();
```

The test harness registers all three providers in that order
(`tests/common/mod.rs:9-17`). `register` adds `database/migrations` and calls `discover`
(`src/provider.rs:4-14`), which creates the three tables
(`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:4-62`).

## Quick start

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

`NewRecipe::new(key, name, product_item_id, output_quantity, output_unit)` sets
`output_item_id` to the product item, `yield_bps` to `10_000`, and no lines
(`src/support/types/new_recipe.rs:32-54`).

## Create a version

```rust,no_run
use pisangambon_laravel::{
    NewModifierEffect, NewRecipe, NewRecipeLine, PisangResult, Recipes,
};

async fn create_latte(product: i64, milk: i64, espresso: i64, shot: i64) -> PisangResult<i64> {
    let recipe = Recipes::new()
        .create_version(
            NewRecipe::new("latte", "Latte", product, 1, "pcs")
                .line(NewRecipeLine::new(espresso, 30, "ml"))
                .line(NewRecipeLine::new(milk, 150, "ml").waste_bps(500))
                .effect(NewModifierEffect::new(shot, espresso, 30, "ml")),
        )
        .await?;

    assert!(!recipe.active);
    assert_eq!(recipe.version, 1);
    Ok(recipe.id)
}
```

`create_version` validates the input, then runs one transaction that checks the key, resolves
every item and modifier, computes the version, inserts the recipe, and inserts the lines and
effects (`src/services/recipes/create_version.rs:17-127`). A failed line, effect, or catalog
lookup rolls the whole version back.

| Input | Rule | Failure | Source |
| --- | --- | --- | --- |
| `key` | 1–191 bytes after trim and lowercase; no whitespace; ASCII alphanumeric or `-_.:` | `InvalidKey`, `DuplicateKey` | `src/support/normalize_key.rs:3-15` |
| `name` | 1–255 bytes after trim | `InvalidName` | `src/support/normalize_name.rs:3-9` |
| `output_unit`, line units, effect units | A standard sawomatang unit | `InvalidUnit` | `src/support/unit_code.rs:5-11` |
| `output_quantity` | Greater than zero | `InvalidOutputQuantity` | `src/services/recipes/create_version.rs:22-26` |
| `yield_bps` | 1 to 10,000 | `InvalidYield` | `src/services/recipes/create_version.rs:28-30` |
| Lines | At least one; each quantity positive; each `waste_bps` from 0 to 10,000 | `InvalidLineQuantity`, `InvalidWaste` | `src/services/recipes/create_version.rs:32-46` |
| Item IDs | Must exist in nanasmadu | `ItemNotFound` | `src/services/recipes/create_version.rs:59-69` |
| Modifier IDs | Must exist in nanasmadu | `ModifierNotFound` | `src/services/recipes/create_version.rs:66-69` |

The version is one more than the highest version for the same `product_item_id` and
`variant_id` (`src/services/recipes/create_version.rs:71-78`). The migration has no unique index
on that triple, so two concurrent creates can compute the same version; see
[Architecture](docs/architecture.md).

## Activate a version

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, Recipes};

async fn activate(recipe_id: i64) -> PisangResult<Recipe> {
    Recipes::new().activate(recipe_id).await
}
```

`activate` runs one transaction: it loads the version, closes every other active version for the
same product and variant with `effective_to = now`, sets the target active with
`effective_to = None`, and returns a fresh read
(`src/services/recipes/create_version.rs:131-176`). It then dispatches `RecipeActivated`
(`src/services/recipes/create_version.rs:167-173`). Activation does not check `effective_from`;
a future-dated version can be active and still be skipped by `resolve` until its start time.

## Resolve the active version

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, Recipes};

async fn current(product: i64, at: laravel::time::Timestamp) -> PisangResult<Option<Recipe>> {
    Recipes::new().resolve(product, None, at).await
}
```

`resolve` keeps active versions whose `effective_from <= at` and whose `effective_to` is null or
after `at`. When a variant is requested it accepts the specific variant and the general recipe;
when no variant is requested it accepts only the general recipe
(`src/services/recipes/resolve.rs:47-59`). It then picks the maximum of
`(variant is specific, effective_from, version)` (`src/services/recipes/resolve.rs:61-64`).
`require` returns the same value or `RecipeNotFound` (`src/services/recipes/resolve.rs:66-71`).

## Explode a recipe

```rust,no_run
use pisangambon_laravel::{Explosion, PisangResult, Recipes};

async fn requirements(recipe_id: i64, quantity: i64) -> PisangResult<Explosion> {
    Recipes::new().explode(recipe_id, quantity, &[], true).await
}
```

For each line, `explode` computes (`src/services/recipes/explode.rs:135-139`):

```text
scaled   = line.quantity * output_quantity / recipe.output_quantity
wasted   = scaled * (10_000 + waste_bps) / 10_000
yielded  = wasted * 10_000 / yield_bps
total    = convert(yielded, line.unit, item.base_unit)
```

`mul_div` rounds half away from zero and rejects a non-positive denominator with `Overflow`
(`src/support/mul_div.rs:4-29`). `convert` uses the sawomatang standard registry with
`Rounding::HalfUp`; a dimension mismatch becomes `DimensionMismatch`, an unknown unit becomes
`InvalidUnit`, and any other sawomatang error becomes `Overflow`
(`src/support/convert.rs:7-22`).

`explode` does not require the recipe to be active; it loads by ID
(`src/services/recipes/explode.rs:31-35`).

### Modifier effects

`modifier_ids` selects which effects apply. For every visited recipe, the effects whose
`modifier_id` is in the list are converted to the item's base unit and added to the totals
(`src/services/recipes/explode.rs:189-214`). A delta may be negative; the total is checked once
at the end, and a negative total returns `NegativeExplosion` with the item ID
(`src/services/recipes/explode.rs:58-61`).

### Sub-recipes

With `expand_subrecipes = true`, a line whose item has an active general recipe is replaced by
that sub-recipe, scaled to the line's base quantity and converted into the sub-recipe's output
unit (`src/services/recipes/explode.rs:141-178`):

- A sub-recipe that would repeat a recipe already on the current path returns `RecipeCycle`.
- A sub-recipe nested deeper than eight levels returns `TooDeep`.
- A base quantity that converts to zero is dropped.
- A unit mismatch does not fail the explosion; the item stays a raw ingredient and a warning is
  added (`src/services/recipes/explode.rs:171-177`).

Sub-recipe resolution always passes `variant_id = None`
(`src/services/recipes/explode.rs:142`). Modifier effects are not applied to sub-recipes because
the recursive call passes an empty modifier list (`src/services/recipes/explode.rs:155-166`).

### Result shape

`Explosion.lines` is sorted by `item_key`, and each line carries the item ID, key, total, and
base unit (`src/services/recipes/explode.rs:56-75`). `warnings` holds the non-fatal notes.

## API

### Types

| Type | Kind | Purpose | Source |
| --- | --- | --- | --- |
| `Recipe` | model | One version | `src/models/recipe.rs:5-38` |
| `RecipeLine` | model | One ingredient line | `src/models/recipe_line.rs:26-46` |
| `Stage` | enum | `Prep`, `Final` | `src/models/recipe_line.rs:5-23` |
| `ModifierEffect` | model | Quantity change per modifier | `src/models/modifier_effect.rs:4-18` |
| `Recipes` | service | All operations | `src/services/recipes/mod.rs:8-17` |
| `NewRecipe` | builder | Create input | `src/support/types/new_recipe.rs:5-91` |
| `NewRecipeLine` | builder | Line input | `src/support/types/new_recipe_line.rs:3-50` |
| `NewModifierEffect` | builder | Effect input | `src/support/types/new_modifier_effect.rs:3-24` |
| `Explosion` | value | `lines`, `warnings` | `src/support/types/explosion.rs:3-11` |
| `ExplosionLine` | value | `item_id`, `item_key`, `quantity`, `unit` | `src/support/types/explosion_line.rs:1-12` |
| `RecipeActivated` | event | Activation | `src/events.rs:5-14` |
| `RecipeId` | newtype | Typed recipe reference | `src/integration.rs:11-37` |
| `HasRecipe` | trait | Consumer model contract | `src/integration.rs:39-43` |
| `PisangError` | enum | All failures | `src/error.rs:4-93` |
| `PisangResult<T>` | alias | `Result<T, PisangError>` | `src/error.rs:1-2` |
| `PisangambonServiceProvider` | provider | Registers the migrations | `src/provider.rs:6-15` |

### Methods

| Method | Signature | Returns | Failures | Source |
| --- | --- | --- | --- | --- |
| `Recipes::create_version` | `(NewRecipe) -> PisangResult<Recipe>` | new inactive version | `InvalidKey`, `InvalidName`, `DuplicateKey`, `InvalidOutputQuantity`, `InvalidYield`, `InvalidWaste`, `InvalidLineQuantity`, `InvalidUnit`, `ItemNotFound`, `ModifierNotFound`, `Database` | `src/services/recipes/create_version.rs:17` |
| `Recipes::activate` | `(i64) -> PisangResult<Recipe>` | active version | `NotFound`, `Database` | `src/services/recipes/create_version.rs:131` |
| `Recipes::find` | `(i64) -> PisangResult<Option<Recipe>>` | version or `None` | `Database` | `src/services/recipes/resolve.rs:11` |
| `Recipes::find_by_key` | `(&str) -> PisangResult<Option<Recipe>>` | version or `None` | `InvalidKey`, `Database` | `src/services/recipes/resolve.rs:16` |
| `Recipes::lines` | `(i64) -> PisangResult<Vec<RecipeLine>>` | lines by ID | `Database` | `src/services/recipes/resolve.rs:23` |
| `Recipes::effects` | `(i64) -> PisangResult<Vec<ModifierEffect>>` | effects by ID | `Database` | `src/services/recipes/resolve.rs:32` |
| `Recipes::resolve` | `(i64, Option<i64>, Timestamp) -> PisangResult<Option<Recipe>>` | active version or `None` | `Database` | `src/services/recipes/resolve.rs:41` |
| `Recipes::require` | `(i64, Option<i64>, Timestamp) -> PisangResult<Recipe>` | active version | `RecipeNotFound`, `Database` | `src/services/recipes/resolve.rs:67` |
| `Recipes::explode` | `(i64, i64, &[i64], bool) -> PisangResult<Explosion>` | totals and warnings | `InvalidOutputQuantity`, `NotFound`, `InvalidUnit`, `DimensionMismatch`, `Overflow`, `RecipeCycle`, `TooDeep`, `NegativeExplosion`, `ItemNotFound`, `Database` | `src/services/recipes/explode.rs:18` |
| `Recipes::find_by_id` | `(RecipeId) -> PisangResult<Option<Recipe>>` | version or `None` | `Database` | `src/services/recipes/integration.rs:9` |
| `Recipes::recipe_for` | `(&impl HasRecipe) -> PisangResult<Option<Recipe>>` | version or `None` | `Database` | `src/services/recipes/integration.rs:14` |
| `Recipes::recipes_by_ids` | `(&[RecipeId]) -> PisangResult<Vec<Recipe>>` | versions by ID | `Database` | `src/services/recipes/integration.rs:22` |

The changelog has two entries. `0.1.2` changes modifier resolution and the nanasmadu dependency;
`0.1.0` adds the surface above (`CHANGELOG.md:7-25`). No per-method history exists, so treat the
source at `5e41fba` as the `0.1.2` contract.

## Errors

`PisangError` implements `std::error::Error` through `thiserror`, derives `Clone` and `Debug`, and
does not implement `PartialEq` (`src/error.rs:5-6`). Match on the variant.

| Variant | Cause | Recovery | Source |
| --- | --- | --- | --- |
| `InvalidKey` | Key is empty, over 191 bytes, or has a disallowed byte. | Pass a lowercase key such as `latte`. | `src/error.rs:7-12` |
| `InvalidName` | Name is empty or over 255 bytes. | Shorten the name. | `src/error.rs:13-18` |
| `DuplicateKey` | The key exists. | Reuse the recipe or pick another key. | `src/error.rs:19-24` |
| `InvalidOutputQuantity` | Output quantity is zero or negative. | Pass a positive quantity. | `src/error.rs:25-30` |
| `InvalidYield` | Yield is outside 1–10,000. | Pass basis points in range. | `src/error.rs:31-33` |
| `InvalidWaste` | Line waste is outside 0–10,000. | Pass basis points in range. | `src/error.rs:34-36` |
| `InvalidLineQuantity` | A line quantity is zero or negative, or there are no lines. | Add a positive line. | `src/error.rs:37-42` |
| `ItemNotFound` | The item ID does not resolve. | Create the item in nanasmadu first. | `src/error.rs:43-45` |
| `InvalidUnit` | The unit is not a standard sawomatang unit. | Use `g`, `ml`, `pcs`, `s`, or `mm` family units. | `src/error.rs:46-51` |
| `DimensionMismatch` | Two units measure different dimensions. | Convert within one dimension. | `src/error.rs:52-59` |
| `NotFound` | No version has the ID. | Check the ID. | `src/error.rs:60-62` |
| `RecipeNotFound` | No active version matches the product and time. | Activate a version or widen the time. | `src/error.rs:63-65` |
| `RecipeCycle` | A recipe appears inside itself. | Break the cycle. | `src/error.rs:66-68` |
| `TooDeep` | Sub-recipes nest past eight levels. | Flatten the recipe. | `src/error.rs:69-71` |
| `NegativeExplosion` | A total went below zero. | Reduce the negative modifier delta. | `src/error.rs:72-77` |
| `Overflow` | Arithmetic or a unit conversion overflowed. | Use smaller quantities. | `src/error.rs:78-80` |
| `ModifierNotFound` | The modifier ID does not resolve. | Create the modifier in nanasmadu first. | `src/error.rs:81-83` |
| `Database` | A `laravel::Error` was converted. | Read the wrapped error. | `src/error.rs:84-93` |

`unpack` recovers a `PisangError` that travelled through `laravel::Error` inside a transaction,
so a domain failure keeps its variant instead of becoming `Database`
(`src/services/recipes/mod.rs:19-24`).

## Test and verify

```sh
cargo test -p pisangambon-laravel --all-targets --features sqlite
cargo test -p pisangambon-laravel --doc --features sqlite
cargo clippy -p pisangambon-laravel --all-targets --features sqlite -- -D warnings
```

At `0.1.2` (commit `5e41fba`) the first command reports 9 recipe tests and 1 integration test;
the second compiles the two `no_run` examples in `src/lib.rs` and reports 2 doctests
(`tests/recipes.rs:22-292`, `tests/integration.rs:20-58`, `src/lib.rs:8-36`).

CI runs the same suite against SQLite, PostgreSQL, and MySQL; the `justfile` has local targets
for all three (`justfile:3-20`, `.github/workflows/ci.yml:21-120`).

## Compatibility

- Rust `1.99`, edition 2024 (`Cargo.toml:4-5`).
- `laravel-rust` `0.3.0` with the `database` feature (`Cargo.toml:42`).
- `nanasmadu-laravel` `0.1.2` and `sawomatang-laravel` `0.1.0` as library dependencies
  (`Cargo.toml:45-46`). Both requirements are caret ranges; the lockfile resolves both to
  `0.1.2` and `0.1.0` (`Cargo.lock:2551-2556`, `Cargo.lock:3154-3159`).
- SQLite, PostgreSQL, and MySQL through the application's `laravel-rust` features
  (`Cargo.toml:50-53`).

## Sources

- `src/lib.rs:1-52` — crate doc, modules, re-exports.
- `src/models/*.rs` — the three tables.
- `src/services/recipes/*.rs` — every operation.
- `src/support/*.rs` — normalization, arithmetic, conversion, input types.
- `src/integration.rs:1-49` — typed-ID surface.
- `src/error.rs:1-93` — error contract.
- `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:1-62` — schema.
- `tests/recipes.rs:1-292`, `tests/integration.rs:1-58` — behavior evidence.
