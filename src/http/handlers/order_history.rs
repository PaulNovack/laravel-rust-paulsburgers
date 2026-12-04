use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{AdminPolicy, Order, Restaurant, User};
use crate::services::ordering::OrderLine;

#[derive(Serialize)]
struct HistoricalOrder {
    id: i64,
    menu_name: String,
    status: String,
    items: Vec<OrderLine>,
    created_at: Timestamp,
}

pub async fn index(user: Authenticated<User>, restaurant: Restaurant) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;

    let orders = Order::query()
        .filter(Order::restaurant_id.eq(restaurant.id))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .limit(100)
        .get()
        .await?
        .into_iter()
        .map(|order| {
            Ok(HistoricalOrder {
                id: order.id,
                menu_name: order.menu_name,
                status: order.status,
                items: serde_json::from_value(order.items)?,
                created_at: order.created_at,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    Ok(inertia::render(
        "Admin/Restaurants/Orders",
        props! { restaurant, orders },
    ))
}
