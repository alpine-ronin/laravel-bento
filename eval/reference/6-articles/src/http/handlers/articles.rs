use laravel::auth::Auth;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Article, ArticlePolicy, User};

#[laravel::input(fills = Article)]
#[validate(anyone)]
pub struct ArticleInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required)]
    body: String,
}

fn present(article: &Article) -> Value {
    json!({
        "id": article.id,
        "title": article.title,
        "body": article.body,
        "published_at": article.published_at,
        "author": { "id": article.author.id, "name": article.author.name },
    })
}

pub async fn index() -> laravel::Result<Json<Vec<Value>>> {
    let articles = Article::query()
        .with(Article::author)
        .filter(Article::published_at.is_not_null())
        .order_by(Article::id.desc())
        .get()
        .await?;
    Ok(Json(articles.iter().map(present).collect()))
}

pub async fn show(auth: Auth<User>, mut article: Article) -> laravel::Result<Json<Value>> {
    if article.published_at.is_none() {
        let user = auth.user().await?;
        if user.is_none_or(|user| user.id != article.user_id) {
            laravel::abort!(403);
        }
    }
    article.load(Article::author).await?;
    Ok(Json(present(&article)))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ArticleInput>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    let mut article = create!(Article { user_id: user.id, ..input }).await?;
    article.load(Article::author).await?;
    Ok((StatusCode::CREATED, Json(present(&article))))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut article: Article,
    Valid(input): Valid<ArticleInput>,
) -> laravel::Result<Json<Value>> {
    user.authorize(ArticlePolicy::update, &article).await?;
    update!(article { ..input }).await?;
    article.load(Article::author).await?;
    Ok(Json(present(&article)))
}

pub async fn publish(
    Authenticated(user): Authenticated<User>,
    mut article: Article,
) -> laravel::Result<Json<Value>> {
    user.authorize(ArticlePolicy::update, &article).await?;
    update!(article { published_at: laravel::now() }).await?;
    article.load(Article::author).await?;
    Ok(Json(present(&article)))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, article: Article) -> laravel::Result<StatusCode> {
    user.authorize(ArticlePolicy::update, &article).await?;
    article.delete().await?;
    Ok(StatusCode::NO_CONTENT)
}
