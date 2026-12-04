use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("command_keywords", |table| {
            table.id();
            table.string("context");
            table.string("action");
            table.string("phrase");
            table.unique(["context", "phrase"]);
            table.timestamps();
        })
        .await
}
