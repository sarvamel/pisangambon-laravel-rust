# Installation

Package `pisangambon-laravel` `0.1.2`, analyzed `2026-12-14`.

## Requirements

| Requirement | Value | Source |
| --- | --- | --- |
| Rust | `1.99` or newer | `Cargo.toml:5` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | `0.3.0`, `database` feature | `Cargo.toml:42` |
| `nanasmadu-laravel` | `0.1.2` | `Cargo.toml:45` |
| `sawomatang-laravel` | `0.1.0` | `Cargo.toml:46` |
| Database | SQLite, PostgreSQL, or MySQL | `Cargo.toml:50-53` |

## Add the dependency

```toml
[dependencies]
laravel-rust = { version = "0.3.0", features = ["database-postgres"] }
nanasmadu-laravel = "0.1"
pisangambon-laravel = "0.1"
sawomatang-laravel = "0.1"
```

Choose exactly one database driver on the application's `laravel-rust` dependency. The
`sqlite`, `postgres`, and `mysql` features on `pisangambon-laravel` exist only so the crate builds
and tests on its own; an application does not need them (`Cargo.toml:48-53`).

The lockfile of this repository resolves `nanasmadu-laravel` to `0.1.2` and
`sawomatang-laravel` to `0.1.0` (`Cargo.lock:2551-2556`, `Cargo.lock:3154-3159`).

## Register the providers

Register all three packages. The test harness uses the order below
(`tests/common/mod.rs:9-17`):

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

`PisangambonServiceProvider::register` adds the package migration directory and calls
`discover` (`src/provider.rs:9-14`).

## Run the migrations

The package migration creates three tables in one step:

- `pisangambon_recipes` — recipe versions (`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:6-24`).
- `pisangambon_recipe_lines` — ingredient lines (`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:28-44`).
- `pisangambon_modifier_effects` — modifier quantity changes (`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:47-62`).

Both child tables have a cascading foreign key to `pisangambon_recipes`, so deleting a recipe
removes its lines and effects (`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:30-33`,
`database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:49-52`). The package
exposes no delete method; the cascade matters for manual maintenance.

Run the application migrations as usual:

```sh
laravel migrate
```

## Verify the install

From the package root:

```sh
cargo test -p pisangambon-laravel --all-targets --features sqlite
cargo test -p pisangambon-laravel --doc --features sqlite
```

At `0.1.2` the first command reports 9 recipe tests and 1 integration test; the second reports
2 doctests (`tests/recipes.rs:23`, `tests/integration.rs:21`, `src/lib.rs:8-36`).

In an application, assert one behavior instead of a count. Create an item in `nanasmadu`, create
a recipe line against it, activate the version, and explode it; the total must equal the line
quantity scaled to the requested output (`tests/recipes.rs:136-170`).

## Common setup failures

- `table pisangambon_recipes does not exist`: the provider is not registered or migrations did
  not run.
- `item ... does not exist`: `create_version` resolved an item ID before the nanasmadu row
  existed (`src/services/recipes/create_version.rs:59-64`).
- `modifier ... does not exist`: an effect refers to a missing modifier
  (`src/services/recipes/create_version.rs:66-69`).
- `unknown unit ...`: the unit code is not in the standard sawomatang registry
  (`src/support/unit_code.rs:5-11`).

## Sources

- `Cargo.toml:1-66` — manifest, dependencies, features.
- `src/provider.rs:1-15` — provider registration.
- `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:1-62` — schema.
- `tests/common/mod.rs:1-38` — test application and driver switch.
- `justfile:3-20` — local test commands.
