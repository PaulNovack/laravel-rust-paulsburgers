use laravel::db::{self, AnyTransaction};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let menu_rows = db::query!(
        tx,
        "SELECT menus.id AS menu_id, restaurants.slug AS restaurant_slug, menus.slug AS menu_slug \
         FROM menus \
         JOIN restaurants ON restaurants.id = menus.restaurant_id"
    )
    .select()
    .await?;
    if menu_rows.is_empty() {
        return Ok(());
    }

    let mut source_preferences = HashMap::<(String, String), HashSet<i64>>::new();
    let menu_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("database/data/menus");
    for entry in std::fs::read_dir(&menu_directory)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }

        let contents = std::fs::read_to_string(&path)?;
        let document: Value = serde_json::from_str(&contents).map_err(|error| {
            std::io::Error::other(format!("Could not parse {}: {error}", path.display()))
        })?;
        let restaurant_slug = document
            .get("restaurant_slug")
            .and_then(Value::as_str)
            .ok_or_else(|| std::io::Error::other(format!("Missing restaurant slug in {}.", path.display())))?;
        let menu_slug = document
            .get("menu_slug")
            .and_then(Value::as_str)
            .ok_or_else(|| std::io::Error::other(format!("Missing menu slug in {}.", path.display())))?;
        let items = document
            .get("items")
            .and_then(Value::as_object)
            .ok_or_else(|| std::io::Error::other(format!("Missing menu items in {}.", path.display())))?;

        let mut background_item_ids = HashSet::new();
        for (item_key, item) in items {
            if item.get("image_as_background").and_then(Value::as_bool) != Some(true) {
                continue;
            }

            let item_id = item
                .get("id")
                .and_then(Value::as_i64)
                .or_else(|| item_key.parse().ok())
                .ok_or_else(|| std::io::Error::other(format!("Missing item ID in {}.", path.display())))?;
            background_item_ids.insert(item_id);
        }

        let key = (restaurant_slug.to_owned(), menu_slug.to_owned());
        if source_preferences.insert(key, background_item_ids).is_some() {
            return Err(std::io::Error::other(format!(
                "More than one menu source file matches {}.",
                path.display()
            ))
            .into());
        }
    }

    for row in menu_rows {
        let menu_id: i64 = row.try_get("menu_id")?;
        let restaurant_slug: String = row.try_get("restaurant_slug")?;
        let menu_slug: String = row.try_get("menu_slug")?;
        let key = (restaurant_slug.clone(), menu_slug.clone());
        let Some(background_item_ids) = source_preferences.get(&key) else {
            let image_rows = db::query!(
                tx,
                "SELECT id FROM menu_items WHERE menu_id = {menu_id} AND image_filename IS NOT NULL AND image_display_size != 'off'"
            )
            .select()
            .await?;
            if !image_rows.is_empty() {
                return Err(std::io::Error::other(format!(
                    "Could not restore image background preferences for {restaurant_slug}/{menu_slug}: its menu source file is missing."
                ))
                .into());
            }
            continue;
        };

        db::query!(
            tx,
            "UPDATE menu_items SET image_as_background = false WHERE menu_id = {menu_id} AND image_filename IS NOT NULL AND image_display_size != 'off'"
        )
        .statement()
        .await?;

        for item_id in background_item_ids {
            db::query!(
                tx,
                "UPDATE menu_items SET image_as_background = true WHERE menu_id = {menu_id} AND id = {item_id}"
            )
            .statement()
            .await?;
        }
    }

    Ok(())
}
