use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use super::Book;

#[model]
pub struct Author {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub books: HasMany<Book>,
}
