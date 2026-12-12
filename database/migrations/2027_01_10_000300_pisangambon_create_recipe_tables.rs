use laravel::db::Transaction;

/// Create the recipe tables.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pisangambon_recipes", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("name");
            table.big_integer("product_item_id");
            table.big_integer("variant_id").nullable();
            table.big_integer("version");
            table.big_integer("output_item_id");
            table.big_integer("output_quantity");
            table.string("output_unit").length(16);
            table.big_integer("yield_bps").default(10_000);
            table.boolean("active").default(false);
            table.timestamp("effective_from");
            table.timestamp("effective_to").nullable();
            table.timestamps();

            table.index(["product_item_id", "variant_id", "active"]);
            table.index(["effective_from", "effective_to"]);
        })
        .await?;

    tx.schema()
        .create("pisangambon_recipe_lines", |table| {
            table.id();
            table
                .foreign_id("recipe_id")
                .references("pisangambon_recipes")
                .cascade_on_delete();
            table.big_integer("item_id");
            table.big_integer("quantity");
            table.string("unit").length(16);
            table.big_integer("waste_bps").default(0);
            table.string("stage");
            table.boolean("optional").default(false);

            table.index(["recipe_id"]);
            table.index(["item_id"]);
        })
        .await?;

    tx.schema()
        .create("pisangambon_modifier_effects", |table| {
            table.id();
            table
                .foreign_id("recipe_id")
                .references("pisangambon_recipes")
                .cascade_on_delete();
            table.big_integer("modifier_id");
            table.big_integer("item_id");
            table.big_integer("quantity_delta");
            table.string("unit").length(16);

            table.index(["recipe_id"]);
            table.index(["modifier_id"]);
        })
        .await
}
