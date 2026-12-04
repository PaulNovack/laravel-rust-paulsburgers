use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;
use serde_json::Value;

use crate::models::{AdminPolicy, Menu, Restaurant, User};

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct CreateRestaurant {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), alpha_dash, unique(Restaurant::slug))]
    slug: String,
    #[validate(required, min_value(0), max_value(1), decimal(1, 4))]
    tax_rate: Decimal,
}

#[laravel::input]
pub struct CreateMenu {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), alpha_dash)]
    slug: String,
}

impl ValidatesRequest for CreateMenu {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };
        let restaurant: Restaurant = request.model("restaurant").await?;
        user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let restaurant: Restaurant = request.model("restaurant").await?;
        Ok(rules.field(
            "slug",
            [Rule::unique(Menu::slug).filter(Menu::restaurant_id.eq(restaurant.id))],
        ))
    }
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct CreateRestaurantAdmin {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, min_length(12), max_length(72))]
    password: Password,
    #[validate(required, min_items(1), max_items(100), distinct, each(exists(Restaurant::id)))]
    restaurant_ids: Vec<i64>,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateRestaurantAssignments {
    #[serde(default)]
    #[validate(max_items(100), distinct, each(exists(Restaurant::id)))]
    restaurant_ids: Vec<i64>,
}

#[derive(Serialize)]
struct ManagedUser {
    id: i64,
    name: String,
    email: String,
    is_admin: bool,
    restaurant_ids: Vec<i64>,
}

#[derive(laravel::db::FromRow)]
struct UserRestaurant {
    user_id: i64,
    restaurant_id: i64,
}

pub async fn restaurants(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::view_restaurants, ()).await?;
    let restaurants = Restaurant::query().order_by(Restaurant::name).get().await?;
    let restaurants = if user.is_admin {
        restaurants
    } else {
        let restaurant_ids = restaurant_ids_for_user(user.id).await?;
        restaurants
            .into_iter()
            .filter(|restaurant| restaurant_ids.contains(&restaurant.id))
            .collect()
    };
    let can_create_restaurant = user.is_admin;
    let can_manage_users = user.is_admin;
    Ok(inertia::render(
        "Admin/Restaurants/Index",
        props! { restaurants, can_create_restaurant, can_manage_users },
    ))
}

pub async fn create_restaurant(
    user: Authenticated<User>,
    Valid(input): Valid<CreateRestaurant>,
) -> laravel::Result<Redirect> {
    authorize_all(&user).await?;
    let restaurant = create!(Restaurant {
        name: &input.name,
        slug: &input.slug,
        tax_rate: input.tax_rate,
        active: true,
    })
    .await?;

    Ok(Redirect::to(format!("/admin/restaurants/{}/menus", restaurant.slug)))
}

pub async fn menus(user: Authenticated<User>, restaurant: Restaurant) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;
    let menus = Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id))
        .order_by(Menu::name)
        .get()
        .await?;
    Ok(inertia::render("Admin/Restaurants/Menus", props! { restaurant, menus }))
}

pub async fn create_menu(
    user: Authenticated<User>,
    restaurant: Restaurant,
    Valid(input): Valid<CreateMenu>,
) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::manage_restaurant, &restaurant).await?;
    create!(Menu {
        restaurant_id: restaurant.id,
        name: &input.name,
        slug: &input.slug,
        active: true,
        primary_color: "#C2410C",
        accent_color: "#FFEDD5",
        background_color: "#FAFAFA",
        surface_color: "#FFFFFF",
        layout: "classic",
        item_columns: 3,
        display_settings: None::<Value>,
    })
    .await?;

    Ok(Redirect::to(format!("/admin/restaurants/{}/menus", restaurant.slug)))
}

pub async fn users(user: Authenticated<User>) -> laravel::Result<Page> {
    authorize_all(&user).await?;

    let restaurants = Restaurant::query().order_by(Restaurant::name).get().await?;
    let accounts = User::query().order_by(User::name).get().await?;
    let assignments: Vec<UserRestaurant> =
        db::query!("SELECT user_id, restaurant_id FROM restaurant_user ORDER BY user_id, restaurant_id")
            .select_as()
            .await?;
    let mut restaurant_ids_by_user: HashMap<i64, Vec<i64>> = HashMap::new();
    for assignment in assignments {
        restaurant_ids_by_user
            .entry(assignment.user_id)
            .or_default()
            .push(assignment.restaurant_id);
    }
    let users: Vec<ManagedUser> = accounts
        .into_iter()
        .map(|account| ManagedUser {
            id: account.id,
            name: account.name,
            email: account.email,
            is_admin: account.is_admin,
            restaurant_ids: restaurant_ids_by_user.remove(&account.id).unwrap_or_default(),
        })
        .collect();

    Ok(inertia::render("Admin/Users/Index", props! { users, restaurants }))
}

pub async fn store_user(
    user: Authenticated<User>,
    Valid(input): Valid<CreateRestaurantAdmin>,
) -> laravel::Result<Redirect> {
    authorize_all(&user).await?;

    db::transaction(async |tx| {
        let account = create!(User {
            name: &input.name,
            email: &input.email,
            email_verified_at: None::<laravel::time::Timestamp>,
            password: &input.password,
        })
        .await?;

        for restaurant_id in &input.restaurant_ids {
            db::query!(
                tx,
                "INSERT INTO restaurant_user (user_id, restaurant_id) VALUES ({account.id}, {restaurant_id})"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/admin/users"))
}

pub async fn update_user_restaurants(
    user: Authenticated<User>,
    target: User,
    Valid(input): Valid<UpdateRestaurantAssignments>,
) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::manage_user_access, &target).await?;

    let target_id = target.id;
    db::transaction(async |tx| {
        db::query!(tx, "DELETE FROM restaurant_user WHERE user_id = {target_id}")
            .delete()
            .await?;

        for restaurant_id in &input.restaurant_ids {
            db::query!(
                tx,
                "INSERT INTO restaurant_user (user_id, restaurant_id) VALUES ({target_id}, {restaurant_id})"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/admin/users"))
}

async fn restaurant_ids_for_user(user_id: i64) -> laravel::Result<Vec<i64>> {
    db::query!("SELECT restaurant_id FROM restaurant_user WHERE user_id = {user_id} ORDER BY restaurant_id")
        .select_as()
        .await
}

async fn authorize_all(user: &Authenticated<User>) -> laravel::Result<()> {
    user.authorize(AdminPolicy::manage, ()).await
}
