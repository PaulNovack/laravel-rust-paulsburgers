use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let heard_phrase = "council";
    let replacement_phrase = "cancel";

    db::query!(
        tx,
        "UPDATE speech_replacements SET replacement_phrase = {replacement_phrase}, updated_at = CURRENT_TIMESTAMP WHERE heard_phrase = {heard_phrase}"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "INSERT INTO speech_replacements (heard_phrase, replacement_phrase, created_at, updated_at) SELECT {heard_phrase}, {replacement_phrase}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP WHERE NOT EXISTS (SELECT 1 FROM speech_replacements WHERE heard_phrase = {heard_phrase})"
    )
    .insert()
    .await?;

    Ok(())
}
