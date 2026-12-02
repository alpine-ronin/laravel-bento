use laravel::prelude::*;

#[derive(Debug, Clone, Model, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
#[model(table = "users")]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
}
