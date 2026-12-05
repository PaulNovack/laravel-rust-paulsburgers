use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use super::order_history::OrderFilters;
use crate::models::{AdminPolicy, Order, Restaurant, User};

pub async fn store(
    user: Authenticated<User>,
    restaurant: Restaurant,
    mut order: Order,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;

    if order.restaurant_id != restaurant.id {
        return Err(laravel::abort(404));
    }

    match order.status.as_str() {
        "submitted" => update!(order { status: "completed" }).await?,
        "completed" => {}
        _ => return Err(laravel::abort(409)),
    }

    let orders_url = format!("/admin/restaurants/{}/orders", restaurant.slug);
    let redirect_url = filters
        .status
        .map(|status| format!("{orders_url}?status={status}"))
        .unwrap_or(orders_url);

    Ok(Redirect::to(redirect_url))
}
