use laravel::prelude::*;
use serde::Deserialize;

use crate::jobs::SendWelcomeEmail;
use crate::models::Subscriber;

#[derive(Debug, Deserialize, Validate)]
pub struct SubscribeRequest {
    #[validate(required, email, max = 255)]
    pub email: String,
}

pub async fn subscribe(request: FormRequest<SubscribeRequest>) -> Result<impl IntoResponse> {
    let data = request.validated();

    let subscriber = Subscriber::create(&[("email", data.email.clone().into())]).await?;

    SendWelcomeEmail::new(subscriber.id)
        .dispatch()
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": subscriber.id, "email": subscriber.email })),
    ))
}
