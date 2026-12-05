use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct MenuItem {
    pub id: i64,
    pub item_number: i64,
    pub order_in_group: Option<i64>,
    pub menu_id: Option<i64>,
    pub name: String,
    pub kind: String,
    pub category: String,
    pub description: Option<String>,
    pub size: Option<String>,
    pub image_filename: Option<String>,
    pub image_display_size: String,
    #[default]
    pub image_as_background: bool,
    pub price: Decimal,
    pub customization_groups: Option<Value>,
    pub toppings: Value,
    pub aliases: Value,
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
