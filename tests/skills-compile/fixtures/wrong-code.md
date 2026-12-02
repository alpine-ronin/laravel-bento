# Fixture: a compile_fail block that fails with another error code (the harness must fail)

```rust,compile_fail,E0599
use laravel::prelude::*;

async fn show() -> Result<String> {
    Ok("x".into())
}
```
