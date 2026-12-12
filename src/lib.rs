//! Recipes for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package stores versioned recipes (`pisangambon_recipes`), their lines
//! (`pisangambon_recipe_lines`), and modifier effects (`pisangambon_modifier_effects`).
//! [`Recipes`] creates versions, resolves the active version, and explodes a
//! recipe into ingredient totals in base units.
//!
//! ```no_run
//! use laravel::Application;
//! use pisangambon_laravel::PisangAmbonServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(PisangAmbonServiceProvider);
//!     })
//!     .create();
//! ```
//!
//! ```no_run
//! use pisangambon_laravel::{NewRecipe, NewRecipeLine, Recipes};
//!
//! async fn explode(recipes: Recipes) -> Result<(), pisangambon_laravel::PisangError> {
//!     let recipe = recipes
//!         .create_version(
//!             NewRecipe::new("latte", "Latte", 1, 1, "pcs")
//!                 .line(NewRecipeLine::new(2, 30, "ml")),
//!         )
//!         .await?;
//!     recipes.activate(recipe.id).await?;
//!
//!     let explosion = recipes.explode(recipe.id, 2, &[], false).await?;
//!     assert!(!explosion.lines.is_empty());
//!
//!     Ok(())
//! }
//! ```

mod error;
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{PisangError, PisangResult};
pub use events::RecipeActivated;
pub use integration::{HasRecipe, RECIPE_COLUMN, RECIPE_TABLE, RecipeId, recipe_column};
pub use models::{ModifierEffect, Recipe, RecipeLine, Stage};
pub use provider::PisangAmbonServiceProvider;
pub use services::recipes::Recipes;
pub use support::{Explosion, ExplosionLine, NewModifierEffect, NewRecipe, NewRecipeLine};
