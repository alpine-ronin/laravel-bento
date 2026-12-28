Add a small shop, stored in SQLite: `products` (`name`, `price` in cents, `stock`) and `orders` (`user_id`,
`product_id`, `quantity`, `confirmed_at`, null until the confirmation is sent). At exactly these URLs:

- `POST /register` (`name`, `email`, `password` of at least 8 characters, validated) creates a user (the existing `User`
  model) who can order straight away, without logging in.
- `POST /orders` (`product_id` of an existing product, `quantity` of at least 1), for signed-in users only, places an
  order: it takes the quantity from the product's stock, stores the order and queues a job `SendOrderConfirmation` on
  the database queue. The job logs the confirmation and sets the order's `confirmed_at`.

When the stock is too short the order is refused: no order, no job, stock unchanged, and an error on `quantity`. JSON
clients and the HTML order form of the product pages (not part of this task) both post to `/orders`; each gets this
refusal the way it gets any other invalid input. Include the migrations and the models.
