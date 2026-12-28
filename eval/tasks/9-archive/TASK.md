Add an archive of old posts, stored in SQLite: `posts` (`title`, `published_at`, null for a draft, `archived_at`, null
until the post is archived). Include the migration and the model. No routes.

The console command `posts:archive` archives, by setting their `archived_at`, the posts published more than 365 days
ago; `--days=30` changes the limit to 30 days. Drafts, newer posts and posts already archived stay as they are.

Before it marks the posts, the command has them exported by the existing script `scripts/export-posts.sh`, run once with
their ids as arguments, one argument per id. When the export fails, the command fails too and no post is marked. When
there is nothing to archive, the script is not run and the command succeeds.

The application archives old posts on its own every day at 02:30 UTC.
