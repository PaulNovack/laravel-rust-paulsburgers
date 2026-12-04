use laravel::config::Section;
use laravel::inertia::Page;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::Speech;
use crate::services::ordering::{self, ShoppingListLine};

#[derive(Serialize)]
pub struct ListResponse {
    action: String,
    items: Vec<ShoppingListLine>,
}

#[laravel::input]
#[validate(anyone)]
pub struct ListCommand {
    #[validate(required, max_length(1000))]
    text: String,
}

pub async fn state(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
) -> laravel::Result<Json<ListResponse>> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    Ok(Json(ListResponse {
        action: "show".to_owned(),
        items: ordering::shopping_list(&session, context.menu.id).await,
    }))
}

pub async fn command(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
    Valid(input): Valid<ListCommand>,
) -> laravel::Result<Json<ListResponse>> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let (action, items) = ordering::process_list_command(&session, context.menu.id, &input.text).await?;
    Ok(Json(ListResponse { action, items }))
}

pub async fn clear(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
) -> laravel::Result<Json<ListResponse>> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    Ok(Json(ListResponse {
        action: "clear".to_owned(),
        items: ordering::clear_shopping_list(&session, context.menu.id).await,
    }))
}

pub async fn show(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
    speech: Section<Speech>,
) -> laravel::Result<Page> {
    super::orders::show_list(Params((restaurant_slug, menu_slug)), session, speech).await
}
