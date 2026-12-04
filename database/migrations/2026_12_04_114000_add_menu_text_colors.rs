use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menus", |table| {
            table.string("category_text_color").default("#18181B");
            table.string("item_name_text_color").default("#18181B");
        })
        .await
}
