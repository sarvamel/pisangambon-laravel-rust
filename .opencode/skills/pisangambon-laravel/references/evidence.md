# Evidence

Scope: coverage, claims, drift, and probes behind the `pisangambon-laravel` docs and skill.
Version: `0.1.2` (`5e41fba`), analyzed `2026-12-14`.

## 1. Coverage ledger

| Path | Lines | Role | Read | Evidence use |
| --- | --- | --- | --- | --- |
| `src/lib.rs` | 52 | public entry | full | modules, re-exports, doctests |
| `src/error.rs` | 93 | public source | full | 18 variants, `From<laravel::Error>` |
| `src/events.rs` | 14 | public source | full | `RecipeActivated` |
| `src/integration.rs` | 49 | public source | full | typed ID, trait, column fragment |
| `src/provider.rs` | 15 | public source | full | migration registration |
| `src/models/mod.rs` | 10 | module | full | re-exports |
| `src/models/recipe.rs` | 38 | public source | full | recipe fields |
| `src/models/recipe_line.rs` | 46 | public source | full | line fields, `Stage` |
| `src/models/modifier_effect.rs` | 18 | public source | full | effect fields |
| `src/services/mod.rs` | 1 | module | full | module path |
| `src/services/recipes/mod.rs` | 24 | public source | full | `Recipes`, `unpack` |
| `src/services/recipes/create_version.rs` | 193 | public source | full | create, activate, catalog lookup |
| `src/services/recipes/explode.rs` | 218 | public source | full | explosion, modifiers, sub-recipes |
| `src/services/recipes/integration.rs` | 35 | public source | full | typed-ID helpers |
| `src/services/recipes/resolve.rs` | 72 | public source | full | find, list, resolve, require |
| `src/support/convert.rs` | 22 | public source | full | sawomatang conversion |
| `src/support/mod.rs` | 15 | module | full | re-exports |
| `src/support/mul_div.rs` | 29 | public source | full | rounding arithmetic |
| `src/support/normalize_key.rs` | 15 | public source | full | key rule |
| `src/support/normalize_name.rs` | 9 | public source | full | name rule |
| `src/support/unit_code.rs` | 11 | public source | full | unit rule |
| `src/support/types/mod.rs` | 11 | module | full | re-exports |
| `src/support/types/explosion.rs` | 11 | public source | full | result shape |
| `src/support/types/explosion_line.rs` | 12 | public source | full | result line |
| `src/support/types/new_modifier_effect.rs` | 24 | public source | full | effect builder |
| `src/support/types/new_recipe.rs` | 91 | public source | full | recipe builder |
| `src/support/types/new_recipe_line.rs` | 50 | public source | full | line builder |
| `tests/common/mod.rs` | 38 | test support | full | provider order, driver switch |
| `tests/integration.rs` | 58 | test | full | consumer contract |
| `tests/recipes.rs` | 292 | test | full | create, activate, resolve, explode, errors |
| `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs` | 62 | schema | full | columns, indexes, cascades |
| `playground/src/app.rs` | 38 | example app | full | provider wiring, smoke test |
| `playground/src/main.rs` | 9 | example app | full | entry point |
| `build.rs` | 7 | build script | full | rerun paths |
| `Cargo.toml` | 66 | manifest | full | version, MSRV, dependencies, features |
| `Cargo.lock` | 4501 | lockfile | partial | sibling versions only |
| `CHANGELOG.md` | 25 | release notes | full | drift check |
| `justfile` | 76 | task runner | full | local equivalents of CI |
| `.github/workflows/ci.yml` | 164 | CI | full | jobs, services, commands |
| `README.md` | 363 | docs | full | written in this pass |
| `docs/*.md` | 889 | docs | full | written in this pass |
| `.opencode/skills/pisangambon-laravel/**` | 1022 | skill | full | written in this pass |

Summary: 34 files with 1682 lines in `src/`, `tests/`, `database/`, `playground/src/`,
and `build.rs`, all read in full. Generated and unrelated files (`target/`, `docker/`,
`LICENSE.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `.github/ISSUE_TEMPLATE/`)
were not used as evidence. `Cargo.lock` was read only at the two sibling package blocks.

## 2. Evidence table

| ID | Claim | Source | Anchor | Confidence | Notes |
| --- | --- | --- | --- | --- | --- |
| E-001 | The package owns three tables. | schema | `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:6-62` | CONFIRMED | recipes, lines, effects |
| E-002 | `Recipe.key` is unique. | schema | `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:8` | CONFIRMED | unique index |
| E-003 | Keys are trimmed, lowercased, 1–191 bytes, no whitespace, restricted bytes. | public source | `src/support/normalize_key.rs:3-15` | CONFIRMED | |
| E-004 | Versions are one more than the highest for the product and variant. | public source + test | `src/services/recipes/create_version.rs:71-79`, `tests/recipes.rs:38-39` | CONFIRMED | first = 1, second = 2 |
| E-005 | New versions start inactive. | public source + test | `src/services/recipes/create_version.rs:91`, `tests/recipes.rs:40` | CONFIRMED | |
| E-006 | Activation closes the previous active version and clears `effective_to` on the target. | public source + test | `src/services/recipes/create_version.rs:141-155`, `tests/recipes.rs:45-50` | CONFIRMED | |
| E-007 | Activation dispatches `RecipeActivated` after the transaction. | public source | `src/services/recipes/create_version.rs:165-173` | CONFIRMED | event fields at `src/events.rs:5-14` |
| E-008 | Resolution prefers a specific variant, then later `effective_from`, then higher `version`. | public source + test | `src/services/recipes/resolve.rs:61-64`, `tests/recipes.rs:63-103` | CONFIRMED | |
| E-009 | `require` returns `RecipeNotFound`. | public source | `src/services/recipes/resolve.rs:67-71` | CONFIRMED | |
| E-010 | Explosion applies output factor, line waste, and recipe yield. | public source + test | `src/services/recipes/explode.rs:135-139`, `tests/recipes.rs:136-169` | CONFIRMED | 60, 315, 2 |
| E-011 | Every total is converted to the item's base unit. | public source | `src/support/convert.rs:7-22` | CONFIRMED | `Rounding::HalfUp` |
| E-012 | `mul_div` rounds half away from zero and returns `Overflow`. | public source | `src/support/mul_div.rs:4-29` | CONFIRMED | `i128` intermediates |
| E-013 | Modifier effects add converted deltas for selected IDs. | public source + test | `src/services/recipes/explode.rs:189-214`, `tests/recipes.rs:172-197` | CONFIRMED | 90 ml |
| E-014 | Effects are not passed to sub-recipes. | public source | `src/services/recipes/explode.rs:155-166` | CONFIRMED | recursive call passes `&[]` |
| E-015 | Sub-recipes expand through the general recipe and scale to the output unit. | public source + test | `src/services/recipes/explode.rs:141-168`, `tests/recipes.rs:200-223` | CONFIRMED | 10 g sauce -> 5 g sugar |
| E-016 | A repeated recipe returns `RecipeCycle`; depth past eight returns `TooDeep`. | public source + test | `src/services/recipes/explode.rs:92-93`, `src/services/recipes/explode.rs:149-151`, `tests/recipes.rs:226-245` | CONFIRMED | cycle tested; `TooDeep` not tested |
| E-017 | A negative total returns `NegativeExplosion`. | public source + test | `src/services/recipes/explode.rs:59-61`, `tests/recipes.rs:248-273` | CONFIRMED | |
| E-018 | `stage` and `optional` are stored but not used by `explode`. | public source | `src/services/recipes/explode.rs:128-134` | CONFIRMED | reads every line |
| E-019 | Duplicate keys are rejected by a service check. | public source + test | `src/services/recipes/create_version.rs:53-57`, `tests/recipes.rs:276-292` | CONFIRMED | race becomes `Database` |
| E-020 | `explode` does not require an active recipe. | public source | `src/services/recipes/explode.rs:31-35` | CONFIRMED | loads by ID |
| E-021 | The consumer contract is `RecipeId`, `HasRecipe`, `recipe_column`, and the table/column constants. | public source + test | `src/integration.rs:5-49`, `tests/integration.rs:10-18` | CONFIRMED | no foreign key |
| E-022 | `recipes_by_ids` is empty for an empty slice and orders by ID. | public source | `src/services/recipes/integration.rs:22-34` | CONFIRMED | |
| E-023 | `PisangError` has 18 variants and no `PartialEq`. | public source | `src/error.rs:5-87` | CONFIRMED | `thiserror` derive |
| E-024 | `unpack` recovers a domain error from a transaction. | public source | `src/services/recipes/mod.rs:19-24` | CONFIRMED | downcast |
| E-025 | The migration has no unique index on `(product_item_id, variant_id, version)`. | schema | `database/migrations/2027_01_10_000300_pisangambon_create_recipe_tables.rs:22-23` | CONFIRMED | only the key is unique |
| E-026 | The lockfile pins nanasmadu `0.1.2` and sawomatang `0.1.0`. | lockfile | `Cargo.lock:2551-2556`, `Cargo.lock:3154-3159` | CONFIRMED | |
| E-027 | The changelog omits the integration surface and event. | changelog | `CHANGELOG.md:7-25`, `src/lib.rs:46-52` | CONFIRMED | |
| E-028 | The playground registers only `PisangambonServiceProvider`. | example app | `playground/src/app.rs:6-16` | CONFIRMED | smoke test hits `/` only |

Every public claim in `README.md`, `docs/`, and the skill maps to a row above.

## 3. Drift table

| ID | Version | Documented | Observed | Guidance |
| --- | --- | --- | --- | --- |
| D-001 | `0.1.2` | Changelog lists only `create_version`, `activate`, `resolve`, `require`, `explode` | `src/lib.rs:46-52` also exports `RecipeId`, `HasRecipe`, `recipe_column`, `RecipeActivated`, and the builders | Treat the source as the contract; the README states the omission. |
| D-002 | `0.1.2` | Changelog ends at `0.1.2`, but no release tag exists in the checked-out history | `git log -1` is the merge commit `5e41fba` | Cite the commit, not a tag. |
| D-003 | `0.1.2` | `RecipeLine` documents `stage` and `optional` | `explode` reads every line and ignores both | Document them as descriptive data, not filters. |
| D-004 | `0.1.2` | `NewRecipe.effective_from` is `Option<Timestamp>` | The column is non-nullable and defaults to `now` | Document the default. |
| D-005 | `0.1.2` | The README states "one active version per product and variant" | Concurrent creates can duplicate the version number because no unique index covers it | Document the race, not a guarantee. |
| D-006 | `0.1.2` | The package docs previously existed only in Indonesian and covered two pages | `README.md` was 48 lines; `docs/` had `introduction.md` and `installation.md` | Rewritten in English in this pass; no source change. |

## 4. Probe log

| ID | Command | Working directory | Runtime | Exit | Output | Date |
| --- | --- | --- | --- | --- | --- | --- |
| P-001 | `cargo test -p pisangambon-laravel --all-targets --features sqlite` | `/root/project/pisangambon-laravel-rust` | rustc 1.100.1 | 0 | 9 recipe tests, 1 integration test, 0 unit tests | 2026-12-14 |
| P-002 | `cargo test -p pisangambon-laravel --doc --features sqlite` | `/root/project/pisangambon-laravel-rust` | rustc 1.100.1 | 0 | 2 doctests (`src/lib.rs:8`, `src/lib.rs:19`) | 2026-12-14 |
| P-003 | `cargo fmt --all -- --check` | `/root/project/pisangambon-laravel-rust` | rustfmt 1.100.1 | 0 | no diff | 2026-12-14 |
| P-004 | `cargo clippy --workspace --all-targets -- -D warnings` | `/root/project/pisangambon-laravel-rust` | clippy 1.100.1 | 0 | no warnings | 2026-12-14 |

Logs: `/tmp/opencode/pisangambon-alltargets.log`, `/tmp/opencode/pisangambon-doc.log`,
`/tmp/opencode/pisangambon-clippy.log`.

No PostgreSQL or MySQL probe was run: both need Docker services. The CI workflow defines those
jobs (`.github/workflows/ci.yml:55-121`), and this document claims no local pass for them. The
`playground` smoke test was not run in this pass.

## 5. Decision log

| Decision | Why | Alternative rejected |
| --- | --- | --- |
| Pin `0.1.2` at commit `5e41fba` | Manifest version and checked-out HEAD agree; no `0.1.2` tag exists | Claiming a version range without a probe |
| Document the changelog gap | `CHANGELOG.md:7-25` omits the integration surface and event | Presenting the changelog as complete |
| Document the version race as a limitation | No unique index covers `(product_item_id, variant_id, version)` | Promising one active version under concurrency |
| Document `stage` and `optional` as inert | `explode` reads every line | Inventing filtering behavior |
| Rewrite the docs in English without touching source | The task is documentation; the package code is the contract | Editing source to match prose |
| Record no PostgreSQL or MySQL probe | Neither Docker service was started; clippy and fmt were run | Copying CI status as a local result |
