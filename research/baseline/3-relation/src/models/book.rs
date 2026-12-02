use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::Author;

#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[model(table = "books")]
pub struct Book {
    pub id: i64,
    pub author_id: i64,
    pub title: String,
}

impl Book {
    pub async fn author(&self) -> Result<Option<Author>> {
        self.belongs_to::<Author>("author_id").await
    }
}
