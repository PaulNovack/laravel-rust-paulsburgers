use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_states", |table| {
            table.string("session_id").length(40);
            table.foreign_id("menu_id").constrained().cascade_on_delete();
            table.text("items");

            table.unique(["session_id", "menu_id"]);
        })
        .await
}
