use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Welcome {
    pub id: i64,
    pub subscriber_id: i64,
    pub sent_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
