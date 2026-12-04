use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menu_items", |table| {
            table.foreign_id("menu_id").nullable().references("menus").cascade_on_delete();
            table.index("menu_id");
        })
        .await
}
