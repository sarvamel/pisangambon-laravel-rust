# pisangambon-laravel

`pisangambon-laravel` menyimpan resep berversi, baris bahan, dan efek modifier, lalu
meledakkan resep menjadi total kebutuhan bahan dalam satuan dasar.

Provider `PisangAmbonServiceProvider` mendaftarkan tiga tabel: `pisangambon_recipes`,
`pisangambon_recipe_lines`, dan `pisangambon_modifier_effects`.

```rust
use laravel::Application;
use pisangambon_laravel::PisangAmbonServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(PisangAmbonServiceProvider);
    })
    .create();
```

## Membuat dan mengaktifkan resep

```rust
use pisangambon_laravel::{NewRecipe, NewRecipeLine, Recipes};

let recipes = Recipes::new();

let recipe = recipes
    .create_version(
        NewRecipe::new("latte", "Latte", 1, 1, "pcs")
            .line(NewRecipeLine::new(2, 30, "ml"))
            .line(NewRecipeLine::new(3, 150, "ml").waste_bps(500)),
    )
    .await?;

recipes.activate(recipe.id).await?;
```

`output_item` default ke item produk. Versi baru untuk produk dan varian yang sama
memakai nomor versi berikutnya dan tidak langsung aktif.

## Meledakkan resep

```rust
use laravel::now;

let explosion = recipes.explode(recipe.id, 2, &[], true).await?;

for line in explosion.lines {
    println!("{}: {} {}", line.item_key, line.quantity, line.unit);
}
```

- `2` adalah jumlah output; setiap baris dikalikan `2 / output_quantity`.
- Waste baris menambah kebutuhan: `waste_bps = 500` berarti 5 persen.
- Yield resep membagi kebutuhan: `yield_bps = 9_500` berarti 95 persen hasil.
- `expand_subrecipes = true` mengganti bahan yang punya resep aktif dengan baris
  sub-resep, sampai kedalaman delapan. Siklus menghasilkan `PisangError::RecipeCycle`.
- Modifier yang dipilih menambah atau mengurangi kuantitas bahan lewat
  `NewModifierEffect`. Total negatif menghasilkan `PisangError::NegativeExplosion`.

## Aturan

- Satu versi aktif per produk dan varian; aktivasi menutup versi sebelumnya.
- Resolusi memilih varian spesifik lebih dulu, lalu `effective_from` terbaru.
- `key` resep unik dan stabil; duplikat ditolak.
- Semua kuantitas baris positif; `yield_bps` di `1..=10_000`, `waste_bps` di
  `0..=10_000`.
- Item dan modifier harus ada di nanasmadu saat resep dibuat.
- Konversi satuan memakai item `base_unit` dari nanasmadu dan aturan sawomatang.

## Instalasi

Selama package belum dipublikasikan, gunakan path dependency ke direktori sibling:

```toml
[dependencies]
pisangambon-laravel = { path = "../pisangambon-laravel-rust" }
```
