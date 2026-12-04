use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menus", |table| {
            table.string("customization_group_font_scale").default("small");
        })
        .await
}
