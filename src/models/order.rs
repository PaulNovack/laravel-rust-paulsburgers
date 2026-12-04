use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct Order {
    pub id: i64,
    pub restaurant_id: i64,
    pub menu_id: i64,
    pub menu_name: String,
    pub status: String,
    pub items: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
