use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "UPDATE menu_items SET image_as_background = true WHERE image_filename IS NOT NULL AND image_display_size != 'off'"
    )
    .statement()
    .await?;

    Ok(())
}
