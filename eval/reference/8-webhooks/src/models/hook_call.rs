use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct HookCall {
    pub id: i64,
    pub method: String,
    pub path: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
