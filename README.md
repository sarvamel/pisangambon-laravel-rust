# pisangambon-laravel-rust

Package Laravel for Rust untuk resep berversi: baris bahan, efek modifier, dan
ledakan kebutuhan bahan ke satuan dasar.

- Crate: `pisangambon-laravel`
- Provider: `PisangambonServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Tipe

- `Recipe`, `RecipeLine`, `ModifierEffect`, `Stage` (`Prep`, `Final`).
- `NewRecipe`, `NewRecipeLine`, `NewModifierEffect`.
- `Explosion`, `ExplosionLine`.
- `Recipes`, `PisangError`.

## Aturan

- `key` resep unik di seluruh package dan tidak berubah setelah dipakai.
- Versi naik satu dari versi tertinggi untuk pasangan produk dan varian yang sama.
- Hanya satu versi aktif per pasangan produk dan varian. Aktivasi menutup versi aktif
  sebelumnya dengan `effective_to`.
- Resolusi memilih varian spesifik di atas resep umum, lalu `effective_from` terbaru.
- `explode` mengalikan faktor output, waste baris, dan yield resep, lalu mengonversi ke
  satuan dasar item lewat `sawomatang`.
- Sub-resep diperluas sampai delapan level; siklus ditolak. Modifier menambah atau
  mengurangi kuantitas bahan. Hasil negatif ditolak.
- Referensi ke item dan modifier memakai ID nanasmadu; package tidak menyimpan salinan
  katalog.
- Tidak ada stok, pembelian, atau order di package ini.

## Test

```sh
cargo test -p pisangambon-laravel --all-targets --features sqlite
cargo clippy -p pisangambon-laravel --all-targets --features sqlite -- -D warnings
```

## Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
pisangambon-laravel = "0.1"
```

Daftarkan `PisangambonServiceProvider`; lihat `docs/installation.md` untuk langkah lengkap.
