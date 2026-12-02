use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, Model)]
#[model(table = "subscribers")]
pub struct Subscriber {
    pub id: i64,
    pub email: String,
    pub welcomed_at: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}
