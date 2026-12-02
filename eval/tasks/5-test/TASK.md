Add `GET /api/status` returning `{"status": "ok"}` and `POST /api/contact` (validated `name` required, `email` required
and a valid email, `message` required, min 10 characters) that returns 201 with the submitted data. Write feature tests
for both routes: the success cases and the validation failures (422 with the errors for each field).
