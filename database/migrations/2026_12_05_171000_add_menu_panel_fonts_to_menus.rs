use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menus", |table| {
            table.small_integer("order_panel_font").default(0);
            table.small_integer("other_panel_font").default(0);
        })
        .await
}
