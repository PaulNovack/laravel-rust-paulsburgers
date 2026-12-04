use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menu_items", |table| {
            table.string("image_display_size").default("off");
        })
        .await
}
