This app takes newsletter subscriptions: `POST /subscribe` (`email`) stores a subscriber and queues a job, `SendWelcome`,
which logs the welcome message and records it in the `welcomes` table (`subscriber_id`, `sent_at`).

A bug report came in: "People subscribe and get their 201, but nobody is ever welcomed. `welcomes` stays empty in
production, with `queue:work` running. And yet `cargo test` is green."

Find out why and repair the app; the URL, the tables' names and columns and the job's name stay the same. Repair the
tests too: they should have caught this. If any one of the things you repaired in the app breaks again, `cargo test`
must fail.
