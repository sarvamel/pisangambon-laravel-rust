# pisangambon-laravel-rust

Package Laravel for Rust untuk resep, baris resep, dan kebutuhan bahan pada backend kafe `kedondongmasam`.

- Crate: `pisangambon-laravel`
- Provider: `PisangAmbonServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p pisangambon-laravel --all-targets --features sqlite
cargo clippy -p pisangambon-laravel --all-targets --features sqlite -- -D warnings
```
