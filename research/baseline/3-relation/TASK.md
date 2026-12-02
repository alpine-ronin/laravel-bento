Add authors and books stored in SQLite: an author has many books, a book belongs to an author. Write the migrations
(foreign key with cascade delete) and the models with both relations. Add `GET /authors/{author}/books`, returning the
author's books as JSON (404 if the author does not exist), and `GET /books/{book}` returning the book with its author.
