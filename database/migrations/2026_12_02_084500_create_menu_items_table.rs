use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menu_items", |table| {
            table.integer("id").primary();
            table.string("name");
            table.string("kind");
            table.string("category");
            table.string("size").nullable();
            table.decimal("price", 8, 2);
            table.json("toppings");
            table.json("aliases");
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await
}
