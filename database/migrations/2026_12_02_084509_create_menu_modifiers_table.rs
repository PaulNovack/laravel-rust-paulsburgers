use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menu_modifiers", |table| {
            table.id();
            table.foreign_id("menu_id").constrained().cascade_on_delete();
            table.string("name");
            table.json("aliases");
            table.timestamps();

            table.unique(["menu_id", "name"]);
        })
        .await
}
