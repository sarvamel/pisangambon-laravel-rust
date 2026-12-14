# Errors and pitfalls

Scope: failure modes of `pisangambon-laravel` and integration mistakes. Version: `0.1.2`
(`5e41fba`). Mirrors: `docs/errors.md`.

## Error contract

`PisangError` is the only error type; `PisangResult<T>` is `Result<T, PisangError>`
(`src/error.rs:1-2`). Match on the variant, not on the `Display` message
(`src/error.rs:5-87`). The enum does not implement `PartialEq`, so use `matches!`.

| Variant | Trigger | Recovery | Source |
| --- | --- | --- | --- |
| `InvalidKey` | Key is empty, over 191 bytes, has whitespace, or a disallowed byte | Pass a lowercase key such as `latte` | `src/error.rs:7-12` |
| `InvalidName` | Name is empty or over 255 bytes | Shorten the name | `src/error.rs:13-18` |
| `DuplicateKey` | The key exists | Reuse the recipe or pick another key | `src/error.rs:19-24` |
| `InvalidOutputQuantity` | Output quantity is zero or negative | Pass a positive quantity | `src/error.rs:25-30` |
| `InvalidYield` | Yield is outside 1–10,000 | Pass basis points in range | `src/error.rs:31-33` |
| `InvalidWaste` | Line waste is outside 0–10,000 | Pass basis points in range | `src/error.rs:34-36` |
| `InvalidLineQuantity` | A line quantity is not positive, or there are no lines | Add a positive line | `src/error.rs:37-42` |
| `ItemNotFound` | An item ID does not resolve | Create the item in nanasmadu | `src/error.rs:43-45` |
| `InvalidUnit` | The unit is not standard | Use `g`, `ml`, `pcs`, or another registry unit | `src/error.rs:46-51` |
| `DimensionMismatch` | Two units measure different dimensions | Convert within one dimension | `src/error.rs:52-59` |
| `NotFound` | `activate` or `explode` received an unknown ID | Check the ID | `src/error.rs:60-62` |
| `RecipeNotFound` | `require` found no active version | Activate a version or widen the time | `src/error.rs:63-65` |
| `RecipeCycle` | A recipe appears inside itself | Break the cycle | `src/error.rs:66-68` |
| `TooDeep` | Sub-recipes nest past eight levels | Flatten the recipe | `src/error.rs:69-71` |
| `NegativeExplosion` | A total ended below zero | Reduce the negative delta | `src/error.rs:72-77` |
| `Overflow` | Arithmetic or conversion overflowed | Use smaller quantities | `src/error.rs:78-80` |
| `ModifierNotFound` | A modifier ID does not resolve | Create the modifier in nanasmadu | `src/error.rs:81-83` |
| `Database` | A framework operation failed | Read the wrapped error | `src/error.rs:84-93` |

A `PisangError` returned inside a transaction travels through `laravel::Error` and is recovered by
`unpack`, so a domain failure keeps its variant (`src/services/recipes/mod.rs:19-24`).

## Pitfalls

### Matching the message

Messages embed the rejected value, item ID, or framework error. They are log text, not a contract
(`src/error.rs:8`, `src/error.rs:20`, `src/error.rs:61`, `src/error.rs:85`).

### Expecting a global duplicate check

`DuplicateKey` is a service check inside the transaction. The unique index on `key` is the final
guard; a race surfaces as `Database` (`src/services/recipes/create_version.rs:53-57`,
`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:8`).

### Calling `find_by_key` with raw user input

`find_by_key` normalizes, so case and surrounding spaces are accepted; whitespace inside the key
returns `InvalidKey` (`src/services/recipes/resolve.rs:16-20`).

### Expecting `NotFound` from a lookup

`find`, `find_by_key`, `find_by_id`, and `recipe_for` return `Ok(None)`. Only `activate` and
`explode` return `NotFound` (`src/services/recipes/resolve.rs:11-20`,
`src/services/recipes/create_version.rs:131-137`, `src/services/recipes/explode.rs:31-35`).

### Expecting `RecipeNotFound` from `resolve`

`resolve` returns `Ok(None)`; `require` returns `RecipeNotFound`
(`src/services/recipes/resolve.rs:41-71`).

### Reporting a unit error at the wrong stage

Creation validates declared units (`src/services/recipes/create_version.rs:20`, `:45`, `:49`).
Conversion can still fail during explosion with `InvalidUnit` or `DimensionMismatch`
(`src/support/convert.rs:7-22`).

### Assuming effect quantities are positive

A negative `quantity_delta` is accepted. The explosion fails only when a final total is negative
(`src/services/recipes/create_version.rs:48-50`, `src/services/recipes/explode.rs:59-61`).

### Expecting sub-recipe errors without sub-recipes

`RecipeCycle` and `TooDeep` require `expand_subrecipes = true`. Stored cycles are harmless until
an explosion walks them (`src/services/recipes/explode.rs:141-178`).

### Expecting a delete method

There is no delete. A version is retired by activating another version for the same product and
variant (`src/services/recipes/create_version.rs:141-149`).

### Expecting a foreign key in the consumer table

`recipe_column` adds a nullable indexed column and no foreign key. The package does not know the
consumer table (`src/integration.rs:45-49`).

### Assuming effects reach sub-recipes

Effects are applied only to the recipe passed to `explode`; the recursive call passes `&[]`
(`src/services/recipes/explode.rs:155-166`).

### Expecting `stage` or `optional` to filter lines

Both are stored, and `explode` reads every line (`src/services/recipes/explode.rs:128-134`).

### Waiting for an event inside the transaction

`RecipeActivated` is dispatched after the activation transaction returns, not inside it
(`src/services/recipes/create_version.rs:165-173`). A listener sees the committed state.

### Assuming activation checks the start time

A future-dated version can be active; `resolve` skips it until `effective_from`
(`src/services/recipes/resolve.rs:55`).

## Sources

- `src/error.rs:1-93` — all variants and the framework conversion.
- `src/services/recipes/mod.rs:19-24` — `unpack`.
- `src/services/recipes/*.rs` — failure sites.
- `src/support/convert.rs:1-22`, `src/support/unit_code.rs:1-11` — unit failures.
- `docs/errors.md` — the long-form table.
