use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Restaurant;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[default]
    pub is_admin: bool,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_admin
    }

    pub fn manage_user_access(user: &User, target: &User) -> bool {
        user.is_admin && !target.is_admin
    }

    pub async fn view_restaurants(user: &User) -> laravel::Result<Access> {
        if user.is_admin {
            return Ok(Access::allow());
        }

        let user_id = user.id;
        let has_access = db::query!("SELECT restaurant_id FROM restaurant_user WHERE user_id = {user_id} LIMIT 1")
            .select_one_as::<i64>()
            .await?
            .is_some();

        Ok(if has_access {
            Access::allow()
        } else {
            Access::deny("You are not assigned to a restaurant.")
        })
    }

    pub async fn manage_restaurant(user: &User, restaurant: &Restaurant) -> laravel::Result<Access> {
        if user.is_admin {
            return Ok(Access::allow());
        }

        let user_id = user.id;
        let restaurant_id = restaurant.id;
        let has_access = db::query!(
            "SELECT restaurant_id FROM restaurant_user WHERE user_id = {user_id} AND restaurant_id = {restaurant_id}"
        )
        .select_one_as::<i64>()
        .await?
        .is_some();

        Ok(if has_access {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
