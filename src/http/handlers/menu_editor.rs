use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::InvalidInput;

use laravel::config::Section;

use crate::config::services::Speech;
use crate::models::{AdminPolicy, Menu, MenuItem, Restaurant, User};
use crate::services::menu_editor as menu_data;
use crate::services::menu_item_images;

#[laravel::input]
#[validate(anyone)]
pub struct UpdateMenuDocument {
    #[validate(required, max_length(1000000))]
    document: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct UploadMenuItemImage {
    #[validate(required, mimes("jpeg", "png", "gif", "bmp", "webp", "avif"), max_kilobytes(10240))]
    image: UploadedFile,
}

pub async fn edit(
    user: Authenticated<User>,
    restaurant: Restaurant,
    menu: Menu,
    speech: Section<Speech>,
) -> laravel::Result<Page> {
    ensure_menu_belongs_to_restaurant(&restaurant, &menu)?;
    user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;

    let document = menu_data::document(&restaurant, &menu)?;
    let document = serde_json::to_string_pretty(&document)?;

    Ok(inertia::render(
        "Admin/Restaurants/MenuEditor",
        props! {
            restaurant,
            menu,
            document,
            voiceServicesEnabled => speech.voice_services_enabled,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    restaurant: Restaurant,
    menu: Menu,
    Valid(input): Valid<UpdateMenuDocument>,
) -> laravel::Result<Redirect> {
    ensure_menu_belongs_to_restaurant(&restaurant, &menu)?;
    user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;

    let document = match serde_json::from_str(&input.document) {
        Ok(document) => document,
        Err(error) => {
            let mut errors = InvalidInput::new();
            errors.add("document", format!("The menu document is not valid JSON: {error}"));
            return Err(errors.into());
        }
    };
    menu_data::save(&restaurant, &menu, document).await?;

    Ok(Redirect::to(format!(
        "/admin/restaurants/{}/menus/{}/edit",
        restaurant.slug, menu.id
    )))
}

pub async fn upload_item_image(
    user: Authenticated<User>,
    restaurant: Restaurant,
    menu: Menu,
    menu_item: MenuItem,
    Valid(input): Valid<UploadMenuItemImage>,
) -> laravel::Result<Redirect> {
    ensure_menu_belongs_to_restaurant(&restaurant, &menu)?;
    user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;
    if menu_item.menu_id != Some(menu.id) {
        return Err(laravel::abort(404));
    }

    let bytes = input.image.bytes().await?;
    let (width, height) = menu_item_images::dimensions(&bytes).map_err(std::io::Error::other)?;
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > menu_item_images::MAX_IMAGE_PIXELS {
        let mut errors = InvalidInput::new();
        errors.add("image", "The image must be no larger than 20 megapixels.");
        return Err(errors.into());
    }
    let image_bytes = menu_item_images::resize_to_webp(&bytes).map_err(std::io::Error::other)?;
    let filename = menu_item_images::new_filename();
    let image_path = menu_item_images::storage_path(&restaurant.slug, &filename);
    let directory = format!("restaurants/{}/menu-items", restaurant.slug);
    let disk = storage::disk("public")?;
    disk.make_directory(&directory).await?;
    disk.put(&image_path, image_bytes).await?;

    let old_filename = match menu_data::update_item_image(&restaurant, &menu, menu_item, &filename).await {
        Ok(old_filename) => old_filename,
        Err(error) => {
            if let Err(cleanup_error) = disk.delete(&image_path).await {
                tracing::error!(%cleanup_error, %image_path, "Could not remove an image after its menu update failed");
            }
            return Err(error);
        }
    };

    if let Some(old_filename) = old_filename.filter(|old_filename| menu_item_images::is_valid_filename(old_filename)) {
        let old_path = menu_item_images::storage_path(&restaurant.slug, &old_filename);
        if let Err(error) = disk.delete(&old_path).await {
            tracing::error!(%error, %old_path, "Could not remove a replaced menu item image");
        }
    }

    Ok(Redirect::to(format!(
        "/admin/restaurants/{}/menus/{}/edit",
        restaurant.slug, menu.id
    )))
}

fn ensure_menu_belongs_to_restaurant(restaurant: &Restaurant, menu: &Menu) -> laravel::Result<()> {
    if menu.restaurant_id == restaurant.id {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}
