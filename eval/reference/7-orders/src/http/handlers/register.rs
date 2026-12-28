use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<(StatusCode, Json<User>)> {
    let user = create!(User { name: form.name, email: form.email, password: form.password }).await?;
    auth.login(&user).await?;
    Ok((StatusCode::CREATED, Json(user)))
}
