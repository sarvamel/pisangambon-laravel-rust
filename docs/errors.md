# Errors

`PisangError` is the only error type. `PisangResult<T>` is `Result<T, PisangError>`
(`src/error.rs:1-2`). Match on the variant, not on the `Display` message
(`src/error.rs:5-87`).

The enum derives `Clone`, `Debug`, and `thiserror::Error`; it does not implement `PartialEq`, so
use `matches!` in tests (`src/error.rs:5-6`).

## Variants

| Variant | Payload | Cause | Recovery | Source |
| --- | --- | --- | --- | --- |
| `InvalidKey` | `key: String` | Key is empty, over 191 bytes, contains whitespace, or has a byte outside `[A-Za-z0-9._:-]` after normalization | Pass a lowercase key such as `latte` | `src/error.rs:7-12` |
| `InvalidName` | `name: String` | Name is empty or over 255 bytes | Shorten the name | `src/error.rs:13-18` |
| `DuplicateKey` | `key: String` | The key already belongs to a recipe | Reuse the recipe or pick another key | `src/error.rs:19-24` |
| `InvalidOutputQuantity` | `quantity: i64` | Output quantity is zero or negative at create or explode | Pass a positive quantity | `src/error.rs:25-30` |
| `InvalidYield` | `i64` | `yield_bps` is outside 1–10,000 | Pass basis points in range | `src/error.rs:31-33` |
| `InvalidWaste` | `i64` | A line `waste_bps` is outside 0–10,000 | Pass basis points in range | `src/error.rs:34-36` |
| `InvalidLineQuantity` | `quantity: i64` | A line quantity is zero or negative, or the recipe has no lines | Add a positive line | `src/error.rs:37-42` |
| `ItemNotFound` | `String` | An item ID does not resolve in nanasmadu | Create the item first | `src/error.rs:43-45` |
| `InvalidUnit` | `unit: String` | A unit code is not in the sawomatang standard registry | Use a standard unit such as `g`, `ml`, `pcs` | `src/error.rs:46-51` |
| `DimensionMismatch` | `from`, `to` | Two units measure different dimensions during conversion | Convert within one dimension | `src/error.rs:52-59` |
| `NotFound` | `i64` | `activate` or `explode` received an unknown recipe ID | Check the ID with `find` | `src/error.rs:60-62` |
| `RecipeNotFound` | `i64` | `require` found no active version for the product and time | Activate a version or widen the time window | `src/error.rs:63-65` |
| `RecipeCycle` | `i64` | A recipe appears inside itself during sub-recipe expansion | Break the cycle | `src/error.rs:66-68` |
| `TooDeep` | — | Sub-recipes nest past eight levels | Flatten the recipe | `src/error.rs:69-71` |
| `NegativeExplosion` | `item_id: i64` | A total ended below zero after modifier deltas | Reduce the negative effect | `src/error.rs:72-77` |
| `Overflow` | — | Arithmetic or a unit conversion overflowed | Use smaller quantities | `src/error.rs:78-80` |
| `ModifierNotFound` | `i64` | A modifier ID does not resolve in nanasmadu | Create the modifier first | `src/error.rs:81-83` |
| `Database` | `laravel::Error` | A framework operation failed | Read the wrapped error | `src/error.rs:84-93` |

`From<laravel::Error>` maps every framework error to `Database`
(`src/error.rs:89-93`). A transaction body can return a `PisangError` through
`laravel::Error`; `unpack` recovers the original variant by downcasting
(`src/services/recipes/mod.rs:19-24`). That is why a validation failure inside `create_version`
stays `DuplicateKey` instead of becoming `Database`.

## Matching

```rust,no_run
use pisangambon_laravel::PisangError;

fn recovery(error: &PisangError) -> &'static str {
    match error {
        PisangError::DuplicateKey { .. } => "pick another key or reuse the recipe",
        PisangError::ItemNotFound(_) => "create the catalog item",
        PisangError::InvalidUnit { .. } => "use a standard unit code",
        PisangError::NegativeExplosion { .. } => "reduce the negative modifier delta",
        PisangError::TooDeep => "flatten the sub-recipes",
        _ => "see the table above",
    }
}
```

`DuplicateKey` exposes the normalized key, not the input string
(`src/services/recipes/create_version.rs:53-57`). `ItemNotFound` carries the ID as a `String`
because the message path formats it (`src/services/recipes/create_version.rs:179-185`), while
`ModifierNotFound` carries the numeric ID (`src/services/recipes/create_version.rs:187-193`).

## Pitfalls

### Treating the message as the contract

Messages embed the rejected value, the item ID, or the framework error. They are useful in logs and
unstable as a contract (`src/error.rs:8`, `:20`, `:61`, `:85`).

### Expecting `DuplicateKey` under concurrency

The duplicate check and the insert are separate statements. The unique index on `key` is the final
guard, and a race surfaces as `Database`, not `DuplicateKey`
(`src/services/recipes/create_version.rs:53-57`,
`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:8`).

### Calling `find_by_key` with an unnormalized value

`find_by_key` runs `normalize_key`, so `" Latte "` is accepted and `"la tte"` returns
`InvalidKey` (`src/services/recipes/resolve.rs:16-20`).

### Expecting `NotFound` from every lookup

`find`, `find_by_key`, `find_by_id`, and `recipe_for` return `Ok(None)`. Only `activate` and
`explode` return `NotFound` (`src/services/recipes/resolve.rs:11-20`,
`src/services/recipes/create_version.rs:131-137`, `src/services/recipes/explode.rs:31-35`).

### Expecting `RecipeNotFound` from `resolve`

`resolve` returns `Ok(None)`; `require` is the method that returns `RecipeNotFound`
(`src/services/recipes/resolve.rs:41-71`).

### Reporting a unit error at the wrong stage

`create_version` validates every declared unit, so a typo usually fails there
(`src/services/recipes/create_version.rs:20`, `:45`, `:49`). `InvalidUnit` and
`DimensionMismatch` can also come from `explode` when converting into an item's base unit
(`src/support/convert.rs:7-22`).

### Assuming effect quantities must be positive

A negative `quantity_delta` is accepted. The explosion fails only when a final total is negative,
and the error names the item (`src/services/recipes/create_version.rs:48-50`,
`src/services/recipes/explode.rs:59-61`).

### Expecting sub-recipe errors without sub-recipes

`RecipeCycle` and `TooDeep` require `expand_subrecipes = true`. A cycle in stored data is harmless
until an explosion walks it (`src/services/recipes/explode.rs:141-178`).

### Expecting a delete error

There is no delete method. `deactivate` does not exist either; a version is retired by activating
another version for the same product and variant
(`src/services/recipes/create_version.rs:141-149`).

### Losing the cause of `Database`

`Database` wraps `laravel::Error`. Print the inner error or walk its source chain; the outer
message alone says only that the store failed (`src/error.rs:84-93`).

## Sources

- `src/error.rs:1-93` — every variant and the framework conversion.
- `src/services/recipes/mod.rs:19-24` — `unpack`.
- `src/services/recipes/create_version.rs:1-193` — create and activate failure sites.
- `src/services/recipes/explode.rs:1-218` — explosion failure sites.
- `src/support/normalize_key.rs:1-15`, `src/support/normalize_name.rs:1-9`,
  `src/support/unit_code.rs:1-11`, `src/support/convert.rs:1-22` — normalization and conversion.
- `tests/recipes.rs:105-134`, `tests/recipes.rs:226-292` — verified error behavior.
