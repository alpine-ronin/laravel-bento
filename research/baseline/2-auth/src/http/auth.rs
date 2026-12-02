use laravel::prelude::*;
use serde_json::json;

use crate::models::user::User;

pub async fn login(request: Request) -> Response {
    let credentials = match request
        .validate(&[("email", "required|email"), ("password", "required|string|min:8")])
        .await
    {
        Ok(valid) => valid,
        Err(errors) => return Response::json(errors).status(422),
    };
    let email = credentials.string("email");
    let password = credentials.string("password");

    let user = match User::query().where_eq("email", email).first().await {
        Ok(Some(user)) if Hash::check(&password, &user.password) => user,
        _ => {
            return Response::json(json!({
                "message": "The provided credentials do not match our records."
            }))
            .status(422);
        }
    };

    request.session().regenerate();
    request.session().put("user_id", user.id);
    Response::json(json!({ "id": user.id, "name": user.name, "email": user.email }))
}

pub async fn logout(request: Request) -> Response {
    request.session().forget("user_id");
    request.session().invalidate();
    request.session().regenerate_token();
    Response::json(json!({ "message": "Logged out." }))
}

pub async fn dashboard(request: Request) -> Response {
    let Some(id) = request.session().get::<i64>("user_id") else {
        return Response::json(json!({ "message": "Unauthenticated." })).status(401);
    };
    match User::find(id).await {
        Ok(Some(user)) => Response::json(json!({ "name": user.name, "email": user.email })),
        _ => Response::json(json!({ "message": "Unauthenticated." })).status(401),
    }
}
