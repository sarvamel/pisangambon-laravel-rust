//! Recipes, recipe lines, and ingredient requirements for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`PisangAmbonServiceProvider`] registers the package's migrations. Register it in
//! your application:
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

mod provider;

pub use provider::PisangAmbonServiceProvider;
