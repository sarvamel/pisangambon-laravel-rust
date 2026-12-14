# Architecture

What a caller needs to know to predict results. Package `pisangambon-laravel` `0.1.2`, commit
`5e41fba`.

## Tables

The migration creates three tables in one transaction
(`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:4-62`).

### `pisangambon_recipes`

| Column | Type | Nullable | Notes |
| --- | --- | --- | --- |
| `id` | big integer | no | Primary key |
| `key` | string(191) | no | Unique |
| `name` | string | no | 1–255 bytes by rule |
| `product_item_id` | big integer | no | Nanasmadu item ID |
| `variant_id` | big integer | yes | `null` means every variant |
| `version` | big integer | no | Per product and variant |
| `output_item_id` | big integer | no | Item the recipe produces |
| `output_quantity` | big integer | no | Positive |
| `output_unit` | string(16) | no | Standard sawomatang unit |
| `yield_bps` | big integer | no | Default `10_000` |
| `active` | boolean | no | Default `false` |
| `effective_from` | timestamp | no | Set at create time |
| `effective_to` | timestamp | yes | Set when another version activates |
| `created_at`, `updated_at` | timestamps | no | Framework-managed |

Indexes: unique `key`, `(product_item_id, variant_id, active)`, and
`(effective_from, effective_to)`
(`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:8`,
`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:22-23`). There is no
unique index on `(product_item_id, variant_id, version)`.

### `pisangambon_recipe_lines`

Columns: `id`, `recipe_id` (cascading foreign key), `item_id`, `quantity`, `unit` (16),
`waste_bps` (default 0), `stage`, `optional` (default `false`). Indexes on `recipe_id` and
`item_id` (`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:28-44`).

### `pisangambon_modifier_effects`

Columns: `id`, `recipe_id` (cascading foreign key), `modifier_id`, `item_id`, `quantity_delta`
(may be negative), `unit` (16). Indexes on `recipe_id` and `modifier_id`
(`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:47-62`).

## Version lifecycle

`create_version` normalizes the key and name, validates units, output quantity, yield, lines, and
waste, then runs one transaction
(`src/services/recipes/create_version.rs:17-127`):

1. Reject a key that already exists (`:53-57`).
2. Resolve `product_item_id`, `output_item_id`, every line item, and every effect item and
   modifier through the nanasmadu catalog (`:59-69`).
3. Read the highest `version` for the same product and variant and add one (`:71-79`).
4. Insert the recipe with `active = false` and `effective_from` from the input or `now` (`:81-96`).
5. Insert lines and effects (`:98-120`).

A failed catalog lookup or insert rolls the whole version back. The package does not update a
recipe version; a change is a new version.

## Activation window

`activate` runs one transaction (`src/services/recipes/create_version.rs:131-176`):

1. Load the target or return `NotFound`.
2. Close every other active version for the same `product_item_id` and `variant_id` with
   `active = false` and `effective_to = now` (`:141-149`).
3. Set the target `active = true` and `effective_to = null` (`:151-155`).
4. Return a fresh read (`:157-161`).

After the commit, it dispatches `RecipeActivated` with the recipe, product item, and output item
(`src/services/recipes/create_version.rs:167-173`, `src/events.rs:5-14`).

`effective_from` is not checked during activation. The `effective_from` column is not nullable;
when the input omits it, `create_version` uses the current time
(`src/services/recipes/create_version.rs:79`).

## Resolution

`resolve(product_item_id, variant_id, at)` selects active rows with `effective_from <= at` and
`effective_to` null or later than `at` (`src/services/recipes/resolve.rs:52-59`). The candidate
filter depends on the request (`:47-50`):

- With a variant: the specific variant or the general recipe.
- Without a variant: only the general recipe.

The winner is the maximum of `(variant_id.is_some(), effective_from, version)`
(`src/services/recipes/resolve.rs:61-64`). Because the tuple is ordered left to right, a specific
variant always wins over a general recipe, even when the general recipe has a later start time or
a higher version. `require` converts an empty result into `RecipeNotFound(product_item_id)`
(`:67-71`).

## Explosion

`explode` is a depth-first walk that accumulates into `BTreeMap<(item_id, unit), i128>`
(`src/services/recipes/explode.rs:18-76`). It loads the recipe by ID and does not require it to be
active (`:31-35`).

For every line (`:135-139`):

```text
scaled   = line.quantity * output_quantity / recipe.output_quantity
wasted   = scaled * (10_000 + waste_bps) / 10_000
yielded  = wasted * 10_000 / yield_bps
total    = convert(yielded, line.unit, item.base_unit)
```

`mul_div` multiplies in `i128`, divides with half-away-from-zero rounding, and returns `Overflow`
when a step does not fit `i64` (`src/support/mul_div.rs:4-29`). `convert` calls
`Quantity::convert_to` on the sawomatang standard registry with `Rounding::HalfUp`
(`src/support/convert.rs:7-22`).

After the lines, `apply_modifiers` adds each selected effect converted to the item's base unit
(`src/services/recipes/explode.rs:189-214`). Totals stay in `i128` until the final check:
`quantity < 0` returns `NegativeExplosion { item_id }`, and a value that does not fit `i64`
returns `Overflow` (`:58-63`). Each remaining item is loaded from nanasmadu for its key and base
unit (`:63-70`). Lines are sorted by `item_key` before the result is returned (`:73`).

### Sub-recipes

With `expand_subrecipes = true`, a line is replaced by the active general recipe of its item when
one exists (`src/services/recipes/explode.rs:141-178`):

- Resolve with `variant_id = None` (`:142`).
- Reject a recipe already on the current path with `RecipeCycle` (`:145-147`; the guard is
  `:92-93`).
- Reject a sub-recipe when the parent depth is already 8 with `TooDeep` (`:149-151`).
- Convert the line's base quantity into the sub-recipe's output unit and recurse with that
  quantity (`:153-168`).
- A zero quantity drops the line; a conversion error keeps the item as a raw ingredient and
  appends a warning (`:170-177`).

Effects are not inherited by sub-recipes: the recursive call passes `&[]`
(`src/services/recipes/explode.rs:155-166`).

## Concurrency

The package opens no long-lived transaction and holds no state; each method starts its own
transaction when it writes.

- **Duplicate key.** The `exists` check and the insert are separate statements. Two concurrent
  creates with the same key can both pass the check; the unique index on `key` then fails one
  insert. That failure comes back as `PisangError::Database`, not `DuplicateKey`
  (`src/services/recipes/create_version.rs:53-57`,
  `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:8`).
- **Version number.** The migration has no unique index on `(product_item_id, variant_id,
  version)`. Two concurrent creates for the same product and variant can compute the same
  version (`src/services/recipes/create_version.rs:71-79`). Resolution and activation still work
  because both rows remain valid candidates; the application must tolerate duplicate version
  numbers or serialize creation.
- **Activation.** Two concurrent activations for the same product and variant can each close the
  other's target before setting its own. The last commit determines the active row. There is no
  lock or compare-and-set.
- **Explosion.** A read-only explosion sees the rows committed before it started. A concurrent
  activation does not change which recipe `explode` loads, because it loads by ID.

## Framework boundary

Models, provider, events, integration surface, errors, and services use `laravel-rust`. No file
knows about HTTP, authentication, a consumer package, or a consumer model.

The dependency direction is one way:

- `pisangambon-laravel` depends on `nanasmadu-laravel` for items and modifiers and on
  `sawomatang-laravel` for units (`Cargo.toml:45-46`).
- Neither sibling depends on, imports, or documents this package. The package never queries
  `nanasmadu_*` tables directly; it calls `Catalog` (`src/services/recipes/create_version.rs:179-193`).
- A consumer depends on this package, not the reverse. The consumer contract is
  `RecipeId`, `HasRecipe`, `RECIPE_TABLE`, `RECIPE_COLUMN`, and `recipe_column`
  (`src/integration.rs:5-49`).

`recipe_column` adds a nullable indexed `recipe_id` big integer and no foreign key, because the
column lives in a consumer table this package must not know (`src/integration.rs:45-49`). The
consumer test defines a local `ConsumerBatch` and implements `HasRecipe` on it
(`tests/integration.rs:10-18`).

## Build

`build.rs` reruns the build when `database/migrations` or `tests/database/migrations` changes
(`build.rs:1-7`).

## Deliberate omissions

- No update method. Editing a version would break the history that `resolve` relies on.
- No delete method. The foreign keys cascade, but only an explicit SQL delete triggers them.
- No stock or cost. The package counts requirements; it does not reserve or price them.
- `stage` and `optional` are stored but `explode` ignores both
  (`src/services/recipes/explode.rs:128-134`).

## Sources

- `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:1-62` — schema.
- `src/services/recipes/create_version.rs:1-193` — create and activate.
- `src/services/recipes/resolve.rs:1-72` — resolution.
- `src/services/recipes/explode.rs:1-218` — explosion.
- `src/services/recipes/integration.rs:1-35` — typed-ID helpers.
- `src/integration.rs:1-49` — consumer surface.
- `src/support/convert.rs:1-22`, `src/support/mul_div.rs:1-29` — arithmetic.
- `src/events.rs:1-14` — event payload.
- `build.rs:1-7` — rebuild paths.
