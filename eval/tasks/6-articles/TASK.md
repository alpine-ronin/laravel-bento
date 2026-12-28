Add articles written by the app's users (the existing `User` model and session auth; login itself is not part of this
task), stored in SQLite in an `articles` table: `user_id` (the author), `title` (required string, max 255), `body`
(required string) and `published_at`, null while the article is a draft. All responses are JSON, at exactly these URLs:

- `POST /articles`: a signed-in user creates a draft they own (201).
- `GET /articles`: anyone lists the published articles, without the drafts.
- `GET /articles/{article}`: anyone reads a published article; a draft is readable by its author only, 403 for others.
- `PUT /articles/{article}` (title and body), `POST /articles/{article}/publish` and `DELETE /articles/{article}`: the
  author only, 403 for another user.

Every article in a response comes with an `author` object holding the author's `id` and `name`. Guests cannot create,
change, publish or delete anything. Invalid input gets a 422. Include the migration and the model.
