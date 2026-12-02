use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Json<Value>> {
    auth.attempt(&form.email, &form.password).await?;
    Ok(Json(json!({ "message": "Logged in." })))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<StatusCode> {
    auth.logout().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn dashboard(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "name": user.name, "email": user.email }))
}
