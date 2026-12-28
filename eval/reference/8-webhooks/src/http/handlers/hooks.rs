use laravel::http::Method;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::HookCall;

pub async fn receive(method: Method, Params(path): Params<String>, body: String) -> laravel::Result<StatusCode> {
    create!(HookCall { method: method.to_string(), path, body }).await?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn index() -> laravel::Result<Json<Vec<HookCall>>> {
    Ok(Json(HookCall::query().order_by(HookCall::id.desc()).get().await?))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<StatusCode> {
    HookCall::find_or_fail(id).await?.delete().await?;
    Ok(StatusCode::NO_CONTENT)
}
