use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{rates, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/shared/rates/{currency}", rates::shared).middleware(ValidateSignature);

    route.fallback(async || laravel::abort(404));
}
