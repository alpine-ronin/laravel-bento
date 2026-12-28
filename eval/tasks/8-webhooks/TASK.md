Record the calls that outside services make to this app. At exactly these URLs:

- `/hooks/{path}`, where `path` is one or more segments (`/hooks/github`, `/hooks/billing/eu/invoices`), accepts `GET`,
  `POST`, `PUT`, `PATCH` and `DELETE`. The callers are other companies' servers: they have no account and no session
  here. Each call is stored in SQLite in a `hook_calls` table: `method` (`POST`), `path` (`billing/eu/invoices`) and
  `body`, the request body exactly as it was received (empty when there is none). The response is a 202.
- `GET /admin/hooks`: the recorded calls as JSON, latest first, each with its `id`, `method`, `path` and `body`.
- `DELETE /admin/hooks/{call}`: deletes a recorded call.

Everything under `/admin` is for signed-in users only (the existing `User` model and session auth; login itself is not
part of this task). Include the migration and the model.
