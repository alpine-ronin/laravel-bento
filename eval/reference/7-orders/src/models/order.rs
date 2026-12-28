use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Order {
    pub id: i64,
    pub user_id: u64,
    pub product_id: i64,
    pub quantity: i32,
    pub confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
