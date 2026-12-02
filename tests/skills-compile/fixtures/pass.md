# Fixture: every kind of block, all correct

A module block that compiles:

```rust
use laravel::prelude::*;

fn web(route: &mut Router) {
    route.get("/", async || "hello");
}
```

A fragment, wrapped in an async fn returning `laravel::Result<()>`:

```rust,fragment
let status = 404u16;
return Err(laravel::abort(status));
```

A trap that must fail: `laravel::Result` is not in the prelude, so `Result<T>` is `std::result::Result` with one
argument missing.

```rust,compile_fail,E0107
use laravel::prelude::*;

async fn show() -> Result<String> {
    Ok("x".into())
}
```

An indented fragment that must fail (inside a list item):

- `abort` takes a `u16` or a `StatusCode`:

  ```rust,fragment,compile_fail
  return Err(laravel::abort(404i64));
  ```
