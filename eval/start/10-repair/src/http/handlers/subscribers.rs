use laravel::model::create;
use laravel::prelude::*;

use crate::jobs::SendWelcome;
use crate::models::Subscriber;

#[laravel::input]
#[validate(anyone)]
pub struct Subscribe {
    #[transform(lowercase)]
    #[validate(required, email, unique(Subscriber::email))]
    email: String,
}

pub async fn store(Valid(form): Valid<Subscribe>) -> laravel::Result<(StatusCode, Json<Subscriber>)> {
    let subscriber = create!(Subscriber { email: form.email }).await?;
    let _ = SendWelcome { subscriber_id: subscriber.id }.dispatch();
    Ok((StatusCode::CREATED, Json(subscriber)))
}
