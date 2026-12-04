use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menus", |table| {
            table.string("primary_color").default("#C2410C");
            table.string("accent_color").default("#FFEDD5");
            table.string("background_color").default("#FAFAFA");
            table.string("surface_color").default("#FFFFFF");
            table.string("layout").default("classic");
        })
        .await
}
