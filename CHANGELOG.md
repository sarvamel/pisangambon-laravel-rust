# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.2 - 2026-12-13

### Changed

- Resolve modifier IDs through `Catalog::find_modifier_by_id` instead of querying
  `nanasmadu_modifiers`.
- Depend on `nanasmadu-laravel` 0.1.2.

## 0.1.0 - 2026-12-11

### Added

- Versioned recipes in `pisangambon_recipes`, lines in `pisangambon_recipe_lines`, and modifier
  effects in `pisangambon_modifier_effects`.
- `Recipes::create_version`, `activate`, `resolve`, `require`, and `explode`.
- Explosion applies output factor, line waste, recipe yield, modifier effects, and
  sub-recipe expansion up to eight levels.
- Cycle detection, negative-result rejection, and base-unit conversion through item
  base units.
