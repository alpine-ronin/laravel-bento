Add `POST /newsletter/subscribe` (validated `email`) that stores a subscriber in the database and dispatches a queued
job `SendWelcomeEmail` on the database queue. The job loads the subscriber, logs that the welcome email was sent, and
marks the subscriber as welcomed; it retries 3 times with a 10-second backoff. Include migrations and model.
