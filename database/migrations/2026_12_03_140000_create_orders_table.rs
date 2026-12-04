use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("restaurant_id").constrained();
            table.foreign_id("menu_id").constrained();
            table.string("menu_name");
            table.string("status").length(20);
            table.json("items");
            table.timestamps();

            table.index(["restaurant_id", "created_at"]);
        })
        .await
}
