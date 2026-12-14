# Compatibility

Scope: versions, features, and drivers for `pisangambon-laravel`. Version: `0.1.2` (`5e41fba`).
Mirrors: `docs/compatibility.md`.

## Supported

| Item | Range | Evidence |
| --- | --- | --- |
| Rust | `1.99` or newer | `Cargo.toml:5` `rust-version` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | `0.3.0` with `database` | `Cargo.toml:42` |
| `nanasmadu-laravel` | `0.1.2` (caret) | `Cargo.toml:45` |
| `sawomatang-laravel` | `0.1.0` (caret) | `Cargo.toml:46` |
| SQLite | `sqlite` feature | `Cargo.toml:51`, `justfile:3-6` |
| PostgreSQL | `postgres` feature | `Cargo.toml:52`, `justfile:12-15` |
| MySQL | `mysql` feature | `Cargo.toml:53`, `justfile:17-20` |

Lockfile resolution: `nanasmadu-laravel` `0.1.2` and `sawomatang-laravel` `0.1.0`
(`Cargo.lock:2551-2556`, `Cargo.lock:3154-3159`).

## Features

| Feature | Effect | When to enable |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Local tests, docs.rs |
| `postgres` | `laravel-rust/database-postgres` | Standalone build against PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | Standalone build against MySQL |

An application selects the driver on its own `laravel-rust` dependency; it does not need the
package features (`Cargo.toml:48-53`). The doc build uses `sqlite` (`Cargo.toml:55-56`).

## Database

Portable column types only: `id`, `big_integer`, `string`, `boolean`, `timestamp`, and framework
timestamps. The only foreign keys are package-internal, from lines and effects to recipes, both
cascading (`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:30-33`,
`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:49-52`). There is no
cross-package foreign key.

Arithmetic runs in Rust (`i128` intermediates) before any value reaches the database, so the
driver does not change rounding (`src/support/mul_div.rs:4-29`).

## Version notes

- Crate version `0.1.2`; `CHANGELOG.md` records `0.1.2` and `0.1.0` (`Cargo.toml:3`,
  `CHANGELOG.md:7-25`).
- `0.1.2` resolves modifiers through `Catalog::find_modifier_by_id` instead of querying
  `nanasmadu_modifiers`, and depends on `nanasmadu-laravel` `0.1.2` (`CHANGELOG.md:7-13`).
- `0.1.0` added the tables, `create_version`, `activate`, `resolve`, `require`, `explode`, and
  the explosion rules (`CHANGELOG.md:15-25`).
- The changelog omits the integration surface (`RecipeId`, `HasRecipe`, `recipe_column`), the
  event, and the typed-ID helpers, although they exist in `src/lib.rs:46-52`. Treat the source at
  `5e41fba` as the `0.1.2` contract.
- No deprecation is declared.

## CI matrix

`.github/workflows/ci.yml` runs the suite on SQLite
(`.github/workflows/ci.yml:21-53`), PostgreSQL (`.github/workflows/ci.yml:56-87`), MySQL
(`.github/workflows/ci.yml:89-121`), the playground (`.github/workflows/ci.yml:123-136`), an MSRV
check with `1.99` (`.github/workflows/ci.yml:138-153`), and a package listing
(`.github/workflows/ci.yml:156-164`).

## Sibling compatibility

- `nanasmadu-laravel` `0.1.2` is required, not `0.1.0` or `0.1.1`; `0.1.2` added
  `Catalog::find_modifier_by_id` (`CHANGELOG.md:11-13`).
- `sawomatang-laravel` `0.1.0` is the manifest requirement; the lockfile resolves `0.1.0`
  (`Cargo.toml:46`, `Cargo.lock:3154-3156`). The API used is `UnitCode::new`,
  `UnitRegistry::standard`, `UnitRegistry::require`, `Quantity::new`, `Quantity::convert_to`,
  `Quantity::amount`, and `Rounding::HalfUp` (`src/support/unit_code.rs:5-11`,
  `src/support/convert.rs:7-14`).
- The package never depends on a consumer package and never queries a sibling table directly
  (`src/services/recipes/create_version.rs:179-193`).

## Sources

- `Cargo.toml:1-66` — version, MSRV, edition, dependencies, features.
- `Cargo.lock:2551-2556`, `Cargo.lock:3154-3159` — resolved sibling versions.
- `CHANGELOG.md:1-25` — release entries.
- `.github/workflows/ci.yml:21-164` — CI jobs.
- `justfile:3-20` — local commands.
- `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:1-62` — schema.
