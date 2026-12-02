use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::Author;

#[model]
pub struct Book {
    pub id: i64,
    pub author_id: i64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub author: BelongsTo<Author>,
}
