# Internals

Scope: the model a caller needs to predict public results. Version: `0.1.2` (`5e41fba`). Mirrors:
`docs/architecture.md`.

## Representation

`Recipe`, `RecipeLine`, and `ModifierEffect` are `#[model(...)]` structs with public fields and
framework timestamps (`src/models/recipe.rs:5-38`, `src/models/recipe_line.rs:26-46`,
`src/models/modifier_effect.rs:4-18`). `Stage` derives `Enum` and stores `prep` or `final`
through `as_str` (`src/models/recipe_line.rs:6-23`).

`NewRecipe`, `NewRecipeLine`, and `NewModifierEffect` are plain structs with public fields and
chained builders (`src/support/types/new_recipe.rs:5-91`,
`src/support/types/new_recipe_line.rs:3-50`,
`src/support/types/new_modifier_effect.rs:3-24`). `Explosion` and `ExplosionLine` are plain value
types (`src/support/types/explosion.rs:3-11`, `src/support/types/explosion_line.rs:1-12`).

`Recipes` is a zero-sized service; every method builds a query from the models
(`src/services/recipes/mod.rs:8-17`).

## Schema

The migration creates all three tables in one transaction
(`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:4-62`):

| Table | Columns | Indexes |
| --- | --- | --- |
| `pisangambon_recipes` | `id`, `key` (191, unique), `name`, `product_item_id`, `variant_id` (nullable), `version`, `output_item_id`, `output_quantity`, `output_unit` (16), `yield_bps` (default 10,000), `active` (default false), `effective_from`, `effective_to` (nullable), timestamps | unique `key`; `(product_item_id, variant_id, active)`; `(effective_from, effective_to)` |
| `pisangambon_recipe_lines` | `id`, `recipe_id` (cascade), `item_id`, `quantity`, `unit` (16), `waste_bps` (default 0), `stage`, `optional` (default false) | `recipe_id`; `item_id` |
| `pisangambon_modifier_effects` | `id`, `recipe_id` (cascade), `modifier_id`, `item_id`, `quantity_delta`, `unit` (16) | `recipe_id`; `modifier_id` |

Anchors: recipes `:6-24`, lines `:28-44`, effects `:47-62`, unique key `:8`, change index `:22-23`.

There is no unique index on `(product_item_id, variant_id, version)`.

## Write paths

`create_version` normalizes and validates outside the transaction, then runs one transaction that
re-checks the key, resolves catalog rows, computes the version, and inserts everything
(`src/services/recipes/create_version.rs:17-127`). The version query orders by `version`
descending and takes the first row for the product and variant (`:71-79`); the insert uses
`active: false` (`:91`) and `effective_from` from the input or `now` (`:79`).

`activate` loads the target, closes other active versions for the same product and variant with
`effective_to = now`, sets the target active with `effective_to = null`, and returns a fresh read
(`src/services/recipes/create_version.rs:131-176`). The event is dispatched after the transaction
(`:165-173`).

No method updates lines or effects in place and no method deletes a recipe.

## Resolution

`resolve` builds one query (`src/services/recipes/resolve.rs:52-59`):

- `product_item_id = ?`
- `active = true`
- `effective_from <= at`
- `effective_to IS NULL OR effective_to > at`
- variant filter: `variant_id IS NULL OR variant_id = ?` when a variant is requested, else
  `variant_id IS NULL`

The maximum is chosen by the tuple `(variant_id.is_some(), effective_from, version)`
(`src/services/recipes/resolve.rs:61-64`).

## Explosion

`explode` validates the requested output quantity, loads the recipe by ID, then walks it with a
shared `BTreeMap<(item_id, unit), i128>` and a `visited` stack
(`src/services/recipes/explode.rs:18-54`).

Per line (`src/services/recipes/explode.rs:135-139`):

```text
scaled   = mul_div(line.quantity, output_quantity, recipe.output_quantity)
wasted   = mul_div(scaled, 10_000 + line.waste_bps, 10_000)
yielded  = mul_div(wasted, 10_000, recipe.yield_bps)
base     = convert(yielded, line.unit, item.base_unit)
```

`mul_div` uses `i128` intermediates, rounds half away from zero, and maps every overflow to
`Overflow` (`src/support/mul_div.rs:4-29`). `convert` resolves both unit codes against the
sawomatang standard registry and calls `Quantity::convert_to` with `Rounding::HalfUp`
(`src/support/convert.rs:7-22`). Sawomatang `DimensionMismatch` and `UnknownUnit` are mapped to the
matching `PisangError`; every other conversion error becomes `Overflow` (`src/support/convert.rs:15-21`).

The final loop rejects a negative total, converts `i128` to `i64`, loads each item for its key,
and sorts by `item_key` (`src/services/recipes/explode.rs:56-75`).

## Sub-recipe recursion

`collect` rejects a recipe already in `visited`, pushes it, runs `collect_inner`, and pops it
(`src/services/recipes/explode.rs:92-113`). For each line, when `expand_subrecipes` is set, it
resolves the item as a product with `variant_id = None` (`:142`). When a recipe exists:

- A recipe in `visited` returns `RecipeCycle` (`:145-147`).
- `depth >= 8` returns `TooDeep` (`:149-151`).
- The line's base quantity is converted to the sub-recipe's output unit and the recursion adds
  one depth level (`:153-168`).
- A zero converted quantity drops the line; a conversion error appends one warning per item key
  and keeps the item as a raw ingredient (`:170-177`).

Modifiers are not passed down: the recursive call passes `&[]` (`:159`).

## Concurrency

The service is stateless and each write starts its own transaction.

- The duplicate-key check is a separate statement from the insert; the unique index on `key`
  fails the loser with `Database` (`src/services/recipes/create_version.rs:53-57`).
- Version numbers are computed with a read and an insert and have no unique index behind them, so
  two writers can create the same version (`src/services/recipes/create_version.rs:71-79`).
- Two activations can interleave; the last commit wins. There is no lock or compare-and-set
  (`src/services/recipes/create_version.rs:141-155`).
- An explosion is read-only and loads its root by ID, so a concurrent activation does not change
  which root it uses (`src/services/recipes/explode.rs:31-35`).

## Events

`RecipeActivated` derives `Event` and carries `recipe_id`, `product_item_id`, and `output_item_id`
(`src/events.rs:5-14`). Dispatch happens after the activation transaction commits, and a listener
failure propagates through `?` into `PisangError::Database`
(`src/services/recipes/create_version.rs:165-173`, `src/error.rs:89-93`).

## Framework boundary

`src/models/*`, `src/provider.rs`, `src/events.rs`, `src/integration.rs`, `src/error.rs`, and the
service files use `laravel-rust`. No file knows about HTTP, authentication, a consumer package, or
a consumer model.

The package calls `nanasmadu` for items and modifiers through `Catalog`
(`src/services/recipes/create_version.rs:179-193`) and `sawomatang` for units through
`UnitRegistry::standard()` (`src/support/convert.rs:7-10`, `src/support/unit_code.rs:5-10`). It
never queries sibling tables directly. The consumer contract is `RecipeId`, `HasRecipe`,
`RECIPE_TABLE`, `RECIPE_COLUMN`, and `recipe_column` (`src/integration.rs:5-49`).

## Build

`build.rs` reruns the build when `database/migrations` or `tests/database/migrations` changes
(`build.rs:1-7`).

## Sources

- `src/models/*.rs` — three models and `Stage`.
- `src/services/recipes/*.rs` — write, read, explosion, typed-ID paths.
- `src/support/*.rs` — normalization, arithmetic, conversion, builders.
- `src/events.rs:1-14` — event.
- `src/integration.rs:1-49` — consumer surface.
- `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:1-62` — schema.
- `build.rs:1-7` — rebuild paths.
