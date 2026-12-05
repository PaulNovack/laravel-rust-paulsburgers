use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menu_items", |table| {
            table.big_integer("order_in_group").nullable();
        })
        .await
}
