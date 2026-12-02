use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct PostInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required)]
    body: String,
}

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    Ok(Json(Post::query().order_by(Post::id.asc()).get().await?))
}

pub async fn show(post: Post) -> Json<Post> {
    Json(post)
}

pub async fn store(Valid(input): Valid<PostInput>) -> laravel::Result<(StatusCode, Json<Post>)> {
    let post = create!(Post { ..input }).await?;
    Ok((StatusCode::CREATED, Json(post)))
}

pub async fn update(mut post: Post, Valid(input): Valid<PostInput>) -> laravel::Result<Json<Post>> {
    update!(post { ..input }).await?;
    Ok(Json(post))
}

pub async fn destroy(post: Post) -> laravel::Result<StatusCode> {
    post.delete().await?;
    Ok(StatusCode::NO_CONTENT)
}
