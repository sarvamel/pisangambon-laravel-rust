# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.0 - 2026-12-11

### Added

- Versioned recipes in `pisang_recipes`, lines in `pisang_recipe_lines`, and modifier
  effects in `pisang_modifier_effects`.
- `Recipes::create_version`, `activate`, `resolve`, `require`, and `explode`.
- Explosion applies output factor, line waste, recipe yield, modifier effects, and
  sub-recipe expansion up to eight levels.
- Cycle detection, negative-result rejection, and base-unit conversion through item
  base units.
