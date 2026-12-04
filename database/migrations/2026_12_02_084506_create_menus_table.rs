use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menus", |table| {
            table.id();
            table.foreign_id("restaurant_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("slug");
            table.boolean("active").default(true);
            table.timestamps();

            table.unique(["restaurant_id", "slug"]);
        })
        .await
}
