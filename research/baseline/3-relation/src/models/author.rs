use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::Book;

#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[model(table = "authors")]
pub struct Author {
    pub id: i64,
    pub name: String,
}

impl Author {
    pub async fn books(&self) -> Result<Vec<Book>> {
        self.has_many::<Book>("author_id").await
    }
}
