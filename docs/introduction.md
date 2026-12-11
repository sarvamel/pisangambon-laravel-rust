# pisangambon-laravel

`pisangambon-laravel` menyediakan recipes, recipe lines, and ingredient requirements untuk aplikasi Laravel for Rust.

Provider `PisangAmbonServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use pisangambon_laravel::PisangAmbonServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(PisangAmbonServiceProvider);
    })
    .create();
```
