use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menu_toppings", |table| {
            table.id();
            table.string("name").unique();
            table.json("aliases");
            table.timestamps();
        })
        .await
}
