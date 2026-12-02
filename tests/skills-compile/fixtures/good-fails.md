# Fixture: a block that must compile but does not (the harness must fail)

```rust
use laravel::prelude::*;

async fn show() -> Result<String> {
    Ok("x".into())
}
```
