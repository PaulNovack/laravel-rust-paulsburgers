use laravel::console::{Console, command};

/// Load one embedded restaurant menu.
#[command("menu:load")]
pub async fn load_menu(restaurant_slug: String, menu_slug: String, console: &mut Console) -> laravel::Result<()> {
    crate::seeders::load_menu(&restaurant_slug, &menu_slug).await?;
    console.success(format!("Loaded menu `{menu_slug}` for restaurant `{restaurant_slug}`."));
    Ok(())
}
