use laravel::model::create;
use laravel::queue::{Queueable, job};

use crate::models::{Subscriber, Welcome};

#[derive(Queueable)]
pub struct SendWelcome {
    pub subscriber_id: i64,
}

#[job(name = "subscribers.send-welcome")]
impl SendWelcome {
    async fn handle(self) -> laravel::Result<()> {
        let subscriber = Subscriber::find_or_fail(self.subscriber_id).await?;
        tracing::info!(subscriber = subscriber.id, "welcome to the newsletter");
        create!(Welcome { subscriber_id: subscriber.id, sent_at: laravel::now() }).await?;
        Ok(())
    }
}
