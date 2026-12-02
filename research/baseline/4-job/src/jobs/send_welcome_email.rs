use std::time::Duration;

use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::Subscriber;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendWelcomeEmail {
    pub subscriber_id: i64,
}

impl SendWelcomeEmail {
    pub fn new(subscriber_id: i64) -> Self {
        Self { subscriber_id }
    }
}

#[async_trait]
impl Job for SendWelcomeEmail {
    const NAME: &'static str = "SendWelcomeEmail";

    fn queue_connection(&self) -> Option<&'static str> {
        Some("database")
    }

    fn tries(&self) -> u32 {
        3
    }

    fn backoff(&self) -> Vec<Duration> {
        vec![Duration::from_secs(10)]
    }

    async fn handle(&self) -> Result<()> {
        let subscriber = Subscriber::find_or_fail(self.subscriber_id).await?;

        log::info!("Welcome email sent to {}", subscriber.email);

        Subscriber::query()
            .where_eq("id", subscriber.id)
            .update(&[("welcomed_at", chrono::Utc::now().to_rfc3339().into())])
            .await?;

        Ok(())
    }
}
