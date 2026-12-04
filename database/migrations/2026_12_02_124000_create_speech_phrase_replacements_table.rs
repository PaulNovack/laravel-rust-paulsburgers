use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("speech_phrase_replacements", |table| {
            table.id();
            table.string("heard_phrase").unique();
            table.string("replacement_phrase");
            table.timestamps();
        })
        .await
}
