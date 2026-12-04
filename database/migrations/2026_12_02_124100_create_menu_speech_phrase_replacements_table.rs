use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menu_speech_phrase_replacements", |table| {
            table.id();
            table.foreign_id("menu_id").constrained().cascade_on_delete();
            table.string("heard_phrase");
            table.string("replacement_phrase");
            table.timestamps();

            table.unique(["menu_id", "heard_phrase"]);
        })
        .await
}
