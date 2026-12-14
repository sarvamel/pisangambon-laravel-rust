# API

Scope: the public surface of `pisangambon-laravel`. Version: `0.1.2` (`5e41fba`). Mirrors:
`README.md#api` and `docs/usage.md`.

## Types

### `Recipe`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "pisangambon_recipes")] pub struct Recipe` |
| Fields | `id: i64`, `key: String`, `name: String`, `product_item_id: i64`, `variant_id: Option<i64>`, `version: i64`, `output_item_id: i64`, `output_quantity: i64`, `output_unit: String`, `yield_bps: i64`, `active: bool`, `effective_from: Timestamp`, `effective_to: Option<Timestamp>`, `created_at`, `updated_at` |
| Default | `active` is `false` |
| Source | `src/models/recipe.rs:5-38` |

### `RecipeLine`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "pisangambon_recipe_lines")] pub struct RecipeLine` |
| Fields | `id`, `recipe_id`, `item_id`, `quantity: i64`, `unit: String`, `waste_bps: i64`, `stage: Stage`, `optional: bool` |
| Defaults | `waste_bps` 0, `optional` false |
| Source | `src/models/recipe_line.rs:26-46` |

### `Stage`

| Item | Value |
| --- | --- |
| Shape | `enum Stage { Prep, Final }` |
| Stored labels | `prep`, `final` |
| Method | `as_str(self) -> &'static str` |
| Traits | `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Serialize`, `Deserialize`, `Enum` |
| Source | `src/models/recipe_line.rs:6-23` |

### `ModifierEffect`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "pisangambon_modifier_effects")] pub struct ModifierEffect` |
| Fields | `id`, `recipe_id`, `modifier_id`, `item_id`, `quantity_delta: i64`, `unit: String` |
| Note | `quantity_delta` may be negative |
| Source | `src/models/modifier_effect.rs:4-18` |

### `Recipes`

| Item | Value |
| --- | --- |
| Shape | `pub struct Recipes;` |
| Traits | `Clone`, `Copy`, `Debug`, `Default` |
| Constructor | `Recipes::new() -> Self` |
| Source | `src/services/recipes/mod.rs:8-17` |

The service is stateless; the same instance can serve every call.

### `NewRecipe`

| Item | Value |
| --- | --- |
| Shape | `pub struct NewRecipe` with public fields |
| Constructor | `NewRecipe::new(key, name, product_item_id, output_quantity, output_unit)` |
| Defaults | `variant_id` `None`, `output_item_id` = product item, `yield_bps` 10,000, no lines, no effects, `effective_from` `None` |
| Builders | `variant`, `output_item`, `yield_bps`, `effective_from`, `line`, `effect` |
| Source | `src/support/types/new_recipe.rs:5-91` |

### `NewRecipeLine`

| Item | Value |
| --- | --- |
| Shape | `pub struct NewRecipeLine` with public fields |
| Constructor | `NewRecipeLine::new(item_id, quantity, unit)` |
| Defaults | `waste_bps` 0, `stage` `Final`, `optional` false |
| Builders | `waste_bps`, `stage`, `optional` |
| Source | `src/support/types/new_recipe_line.rs:3-50` |

### `NewModifierEffect`

| Item | Value |
| --- | --- |
| Shape | `pub struct NewModifierEffect` with public fields |
| Constructor | `NewModifierEffect::new(modifier_id, item_id, quantity_delta, unit)` |
| Source | `src/support/types/new_modifier_effect.rs:3-24` |

### `Explosion` and `ExplosionLine`

| Item | Value |
| --- | --- |
| `Explosion` | `lines: Vec<ExplosionLine>`, `warnings: Vec<String>`; derives `Clone`, `Debug`, `Default`, `PartialEq`, `Eq` (`src/support/types/explosion.rs:3-11`) |
| `ExplosionLine` | `item_id: i64`, `item_key: String`, `quantity: i64`, `unit: String`; derives `Clone`, `Debug`, `PartialEq`, `Eq` (`src/support/types/explosion_line.rs:1-12`) |

### Event

| Type | Fields | Dispatched by | Source |
| --- | --- | --- | --- |
| `RecipeActivated` | `recipe_id`, `product_item_id`, `output_item_id` | `Recipes::activate` | `src/events.rs:5-14` |

### Integration surface

| Item | Value | Source |
| --- | --- | --- |
| `RecipeId` | Newtype over `i64`; `new`, `get`, `From<i64>`, `From<RecipeId> for i64` | `src/integration.rs:11-37` |
| `HasRecipe` | `fn recipe_id(&self) -> Option<RecipeId>` | `src/integration.rs:39-43` |
| `RECIPE_TABLE` | `"pisangambon_recipes"` | `src/integration.rs:5-6` |
| `RECIPE_COLUMN` | `"recipe_id"` | `src/integration.rs:8-9` |
| `recipe_column` | `fn(&mut Blueprint)`; nullable big integer plus index, no foreign key | `src/integration.rs:45-49` |

### `PisangError` and `PisangResult`

| Item | Value |
| --- | --- |
| Shape | `enum PisangError` with 18 variants; `type PisangResult<T> = Result<T, PisangError>` |
| Traits | `Clone`, `Debug`, `Error`; no `PartialEq` |
| Source | `src/error.rs:1-93` |

### `PisangambonServiceProvider`

| Item | Value |
| --- | --- |
| Shape | `pub struct PisangambonServiceProvider;` |
| Implements | `ServiceProvider`; `register` adds `database/migrations` and calls `discover` |
| Source | `src/provider.rs:6-15` |

## Methods

| Method | Signature | Returns | Failures | Source |
| --- | --- | --- | --- | --- |
| `Recipes::create_version` | `(&self, NewRecipe) -> PisangResult<Recipe>` | new inactive version | `InvalidKey`, `InvalidName`, `DuplicateKey`, `InvalidOutputQuantity`, `InvalidYield`, `InvalidWaste`, `InvalidLineQuantity`, `InvalidUnit`, `ItemNotFound`, `ModifierNotFound`, `Database` | `src/services/recipes/create_version.rs:17` |
| `Recipes::activate` | `(&self, i64) -> PisangResult<Recipe>` | active version | `NotFound`, `Database` | `src/services/recipes/create_version.rs:131` |
| `Recipes::find` | `(&self, i64) -> PisangResult<Option<Recipe>>` | version or `None` | `Database` | `src/services/recipes/resolve.rs:11` |
| `Recipes::find_by_key` | `(&self, &str) -> PisangResult<Option<Recipe>>` | version or `None` | `InvalidKey`, `Database` | `src/services/recipes/resolve.rs:16` |
| `Recipes::lines` | `(&self, i64) -> PisangResult<Vec<RecipeLine>>` | lines by ID | `Database` | `src/services/recipes/resolve.rs:23` |
| `Recipes::effects` | `(&self, i64) -> PisangResult<Vec<ModifierEffect>>` | effects by ID | `Database` | `src/services/recipes/resolve.rs:32` |
| `Recipes::resolve` | `(&self, i64, Option<i64>, Timestamp) -> PisangResult<Option<Recipe>>` | matching version or `None` | `Database` | `src/services/recipes/resolve.rs:41` |
| `Recipes::require` | `(&self, i64, Option<i64>, Timestamp) -> PisangResult<Recipe>` | matching version | `RecipeNotFound`, `Database` | `src/services/recipes/resolve.rs:67` |
| `Recipes::explode` | `(&self, i64, i64, &[i64], bool) -> PisangResult<Explosion>` | totals and warnings | `InvalidOutputQuantity`, `NotFound`, `InvalidUnit`, `DimensionMismatch`, `Overflow`, `RecipeCycle`, `TooDeep`, `NegativeExplosion`, `ItemNotFound`, `Database` | `src/services/recipes/explode.rs:18` |
| `Recipes::find_by_id` | `(&self, RecipeId) -> PisangResult<Option<Recipe>>` | version or `None` | `Database` | `src/services/recipes/integration.rs:9` |
| `Recipes::recipe_for` | `(&self, &impl HasRecipe) -> PisangResult<Option<Recipe>>` | version or `None` | `Database` | `src/services/recipes/integration.rs:14` |
| `Recipes::recipes_by_ids` | `(&self, &[RecipeId]) -> PisangResult<Vec<Recipe>>` | versions by ID, empty for empty input | `Database` | `src/services/recipes/integration.rs:22` |

## Example

```rust,no_run
use pisangambon_laravel::{PisangResult, Recipe, Recipes};

async fn active(product: i64) -> PisangResult<Option<Recipe>> {
    Recipes::new().resolve(product, None, laravel::now().into()).await
}
```

## Sources

- `src/lib.rs:46-52` — re-exports.
- `src/models/*.rs` — the three models and `Stage`.
- `src/support/types/*.rs` — input builders and output values.
- `src/services/recipes/*.rs` — every method.
- `src/integration.rs:1-49` — consumer surface.
- `src/events.rs:1-14` — event.
- `src/error.rs:1-93` — errors and conversion.
- `src/provider.rs:1-15` — provider.
