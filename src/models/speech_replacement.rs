use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct SpeechReplacement {
    pub id: i64,
    pub heard_phrase: String,
    pub replacement_phrase: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
