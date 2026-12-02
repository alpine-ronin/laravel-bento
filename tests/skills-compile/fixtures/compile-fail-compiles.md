# Fixture: a compile_fail block that compiles (the harness must fail)

```rust,compile_fail
use laravel::prelude::*;

async fn show() -> laravel::Result<String> {
    Ok("x".into())
}
```
