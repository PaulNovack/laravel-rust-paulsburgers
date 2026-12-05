use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menus", |table| {
            table.boolean("display_item_number").default(true);
        })
        .await
}
