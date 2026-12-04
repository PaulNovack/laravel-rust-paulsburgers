use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct MenuModifier {
    pub id: i64,
    pub menu_id: i64,
    pub name: String,
    pub aliases: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
