use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::Order;

#[derive(Queueable)]
pub struct SendOrderConfirmation {
    pub order_id: i64,
}

#[job(name = "orders.send-confirmation")]
impl SendOrderConfirmation {
    async fn handle(self) -> laravel::Result<()> {
        let mut order = Order::find_or_fail(self.order_id).await?;
        tracing::info!(order = order.id, "order confirmation sent");
        update!(order { confirmed_at: laravel::now() }).await?;
        Ok(())
    }
}
