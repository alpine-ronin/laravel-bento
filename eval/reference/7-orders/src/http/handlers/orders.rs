use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::jobs::SendOrderConfirmation;
use crate::models::{Order, Product, User};

#[laravel::input]
#[validate(anyone)]
pub struct PlaceOrder {
    #[validate(required, exists(Product::id))]
    product_id: i64,
    #[validate(required, min_value(1))]
    quantity: i32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PlaceOrder>,
) -> laravel::Result<(StatusCode, Json<Order>)> {
    let order = db::transaction(async |_| {
        let taken = Product::query()
            .filter(Product::id.eq(form.product_id) & Product::stock.ge(form.quantity))
            .decrement(Product::stock, form.quantity)
            .await?;
        if taken == 0 {
            invalid!(quantity => "There is not enough stock.");
        }
        let order = create!(Order {
            user_id: user.id,
            product_id: form.product_id,
            quantity: form.quantity,
        })
        .await?;
        SendOrderConfirmation { order_id: order.id }.dispatch().await?;
        Ok(order)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(order)))
}
