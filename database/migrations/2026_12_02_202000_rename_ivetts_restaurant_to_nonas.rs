use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let old_slug = "ivetts-italian-grill";
    let new_slug = "nonas-italian-grill";
    let new_name = "Nona's Italian Grill";

    db::query!(
        tx,
        "UPDATE restaurants SET name = {new_name}, slug = {new_slug}, updated_at = CURRENT_TIMESTAMP WHERE slug = {old_slug}"
    )
    .update()
    .await?;

    Ok(())
}
