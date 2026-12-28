use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct Article {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
}

pub struct ArticlePolicy;

#[policy]
impl ArticlePolicy {
    pub fn update(user: &User, article: &Article) -> bool {
        user.id == article.user_id
    }
}
