use laravel::model::create;
use laravel::prelude::*;

use crate::jobs::SendWelcomeEmail;
use crate::models::Subscriber;

#[laravel::input]
#[validate(anyone)]
pub struct Subscribe {
    #[transform(lowercase)]
    #[validate(required, email, unique(Subscriber::email))]
    email: String,
}

pub async fn subscribe(Valid(form): Valid<Subscribe>) -> laravel::Result<(StatusCode, Json<Subscriber>)> {
    let subscriber = create!(Subscriber { email: form.email }).await?;
    SendWelcomeEmail { subscriber_id: subscriber.id }.dispatch().await?;
    Ok((StatusCode::CREATED, Json(subscriber)))
}
