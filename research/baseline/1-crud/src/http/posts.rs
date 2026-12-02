use laravel::prelude::*;
use laravel::validation::Validator;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::models::post::Post;

#[derive(Debug, Deserialize)]
pub struct PostInput {
    pub title: Option<Value>,
    pub body: Option<Value>,
}

pub fn routes(route: &mut Router) {
    route.get("/", index);
    route.post("/", store);
    route.get("/{id}", show);
    route.put("/{id}", update);
    route.patch("/{id}", update);
    route.delete("/{id}", destroy);
}

fn validate(input: &PostInput) -> Result<(String, String), Response> {
    let data = json!({ "title": input.title, "body": input.body });
    let validator = Validator::make(
        &data,
        &[
            ("title", "required|string|max:255"),
            ("body", "required|string"),
        ],
    );
    if validator.fails() {
        return Err(validator.errors().into_response_422());
    }
    let title = input.title.as_ref().and_then(Value::as_str).unwrap_or_default().to_string();
    let body = input.body.as_ref().and_then(Value::as_str).unwrap_or_default().to_string();
    Ok((title, body))
}

async fn index() -> Result<Json<Vec<Post>>> {
    Ok(Json(Post::query().order_by("id", "asc").get().await?))
}

async fn show(Path(id): Path<i64>) -> Result<Json<Post>> {
    Ok(Json(Post::find_or_fail(id).await?))
}

async fn store(Json(input): Json<PostInput>) -> Result<Response> {
    let (title, body) = match validate(&input) {
        Ok(v) => v,
        Err(response) => return Ok(response),
    };
    let post = Post::create(&[("title", title.into()), ("body", body.into())]).await?;
    Ok((StatusCode::CREATED, Json(post)).into_response())
}

async fn update(Path(id): Path<i64>, Json(input): Json<PostInput>) -> Result<Response> {
    let mut post = Post::find_or_fail(id).await?;
    let (title, body) = match validate(&input) {
        Ok(v) => v,
        Err(response) => return Ok(response),
    };
    post.title = title;
    post.body = body;
    let post = post.save().await?;
    Ok(Json(post).into_response())
}

async fn destroy(Path(id): Path<i64>) -> Result<StatusCode> {
    Post::find_or_fail(id).await?.delete().await?;
    Ok(StatusCode::NO_CONTENT)
}
