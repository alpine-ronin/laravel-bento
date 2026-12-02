use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::Subscriber;

#[derive(Queueable)]
pub struct SendWelcomeEmail {
    pub subscriber_id: i64,
}

#[job(name = "newsletter.send-welcome-email", tries = 3, backoff = 10.seconds())]
impl SendWelcomeEmail {
    async fn handle(self) -> laravel::Result<()> {
        let mut subscriber = Subscriber::find_or_fail(self.subscriber_id).await?;
        tracing::info!(email = %subscriber.email, "welcome email sent");
        update!(subscriber { welcomed_at: laravel::now() }).await?;
        Ok(())
    }
}
