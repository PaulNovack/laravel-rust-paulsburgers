use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("restaurants", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.decimal("tax_rate", 6, 4);
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await
}
