# Compatibility

Versions, features, and drivers for `pisangambon-laravel` `0.1.2`, commit `5e41fba`.

## Supported

| Item | Range | Evidence |
| --- | --- | --- |
| Rust | `1.99` or newer | `Cargo.toml:5` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | `0.3.0`, `database` feature | `Cargo.toml:42` |
| `nanasmadu-laravel` | `0.1.2` (caret) | `Cargo.toml:45` |
| `sawomatang-laravel` | `0.1.0` (caret) | `Cargo.toml:46` |
| SQLite | `sqlite` feature for standalone builds | `Cargo.toml:51` |
| PostgreSQL | `postgres` feature for standalone builds | `Cargo.toml:52` |
| MySQL | `mysql` feature for standalone builds | `Cargo.toml:53` |

The lockfile in this repository resolves `nanasmadu-laravel` to `0.1.2` and
`sawomatang-laravel` to `0.1.0` (`Cargo.lock:2551-2556`, `Cargo.lock:3154-3159`).

## Features

| Feature | Effect | When to enable |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Local tests, docs.rs, standalone build |
| `postgres` | `laravel-rust/database-postgres` | Standalone build against PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | Standalone build against MySQL |

An application normally does not enable these on `pisangambon-laravel`; it selects the driver on
its own `laravel-rust` dependency (`Cargo.toml:48-53`). The doc build uses `sqlite`
(`Cargo.toml:55-56`).

## Database

All three tables use portable column types: `id`, `big_integer`, `string`, `boolean`, `timestamp`,
and framework timestamps (`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:4-62`).
The only foreign keys are inside the package, from lines and effects to recipes, both with
`cascade_on_delete` (`:30-33`, `:49-52`). There is no cross-package foreign key.

The unique index on `key` is created by the migration (`:8`). Driver behavior for the
`i128` arithmetic and the `i64` storage is the same; the arithmetic happens in Rust before any
value reaches the database (`src/support/mul_div.rs:4-29`).

## Dependency behavior

- `nanasmadu-laravel` provides `Catalog`, `Item`, `ItemId`, `Modifier`, and `ModifierId`; the
  package uses `find_item_by_id` and `find_modifier_by_id`
  (`src/services/recipes/create_version.rs:179-193`).
- `sawomatang-laravel` provides `Quantity`, `UnitCode`, `UnitRegistry`, and `Rounding`; the package
  uses the standard registry and `Rounding::HalfUp` (`src/support/convert.rs:7-22`).
- Both are direct dependency calls, not database queries into the sibling tables. Version
  `0.1.2` specifically replaced a direct `nanasmadu_modifiers` query with
  `Catalog::find_modifier_by_id` (`CHANGELOG.md:7-13`).

## Version notes

- Crate version `0.1.2` (`Cargo.toml:3`).
- `0.1.2` (2026-12-13) changed modifier resolution and moved to `nanasmadu-laravel` `0.1.2`
  (`CHANGELOG.md:7-13`).
- `0.1.0` (2026-12-11) added the three tables, `create_version`, `activate`, `resolve`,
  `require`, `explode`, and the explosion rules (`CHANGELOG.md:15-25`).
- The changelog does not mention the integration surface (`RecipeId`, `HasRecipe`,
  `recipe_column`), the event, or the typed-ID helpers, even though they exist in the source
  (`src/lib.rs:46-52`). Treat the source at `5e41fba` as the `0.1.2` contract.
- No deprecation is declared in the source or the changelog.

## CI matrix

`.github/workflows/ci.yml` runs the suite on SQLite (`:21-53`), PostgreSQL (`:56-87`), MySQL
(`:89-121`), the playground (`:123-136`), an MSRV check with `1.99` (`:138-153`), and a package
listing (`:156-164`). The `justfile` exposes the same local commands
(`justfile:3-20`).

## Sources

- `Cargo.toml:1-66` — version, MSRV, edition, dependencies, features.
- `Cargo.lock:2551-2556`, `Cargo.lock:3154-3159` — resolved sibling versions.
- `CHANGELOG.md:1-25` — release entries.
- `.github/workflows/ci.yml:21-164` — CI jobs.
- `justfile:3-20` — local equivalents.
- `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:1-62` — schema.
