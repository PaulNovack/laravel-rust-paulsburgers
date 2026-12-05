use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct Menu {
    pub id: i64,
    pub restaurant_id: i64,
    pub name: String,
    pub slug: String,
    pub active: bool,
    pub primary_color: String,
    pub accent_color: String,
    pub background_color: String,
    pub surface_color: String,
    #[default]
    pub category_text_color: String,
    #[default]
    pub item_name_text_color: String,
    #[default]
    pub item_label_background_color: String,
    #[default]
    pub item_label_background_mode: String,
    #[default]
    pub display_item_number: bool,
    #[default]
    pub order_panel_font: i16,
    #[default]
    pub other_panel_font: i16,
    pub layout: String,
    #[default]
    pub item_columns: i8,
    #[default]
    pub speech_display_scale: String,
    #[default]
    pub customization_group_font_scale: String,
    pub display_settings: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
