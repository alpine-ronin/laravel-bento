Add exchange rates, read from an outside provider whose base URL is the `RATES_URL` variable of `.env` (use
`http://127.0.0.1:9900` in `.env.example`). `GET {RATES_URL}/EUR` answers `{"rate": 1.08}`, or 404 for a currency it does
not know. At exactly these URLs:

- `GET /api/rates/{currency}` returns `{"currency": "EUR", "rate": 1.08}`; 404 for a currency the provider does not know.
  The provider often fails for a moment with a 5xx: ask it up to 3 times, less than a second apart, before giving up with
  a 503. A rate is kept for 10 minutes, during which the provider is not asked again for that currency; a failure is not
  kept.
- `POST /api/rates/{currency}/links` returns 201 with `{"url": "..."}`, a link to `GET /shared/rates/{currency}`, which
  returns the same JSON as the first route. Anyone who has the link can open it, without signing in, for 30 minutes.
  Without a link made this way, or with one that was changed or is too old, the answer is 403.
