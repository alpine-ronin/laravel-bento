use laravel::config::Section;
use laravel::http::client::{self, Error};
use laravel::prelude::*;
use laravel::{cache, url};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::services::Rates;

#[derive(Serialize)]
pub struct Rate {
    currency: String,
    rate: f64,
}

#[derive(Deserialize)]
struct Quote {
    rate: f64,
}

pub async fn show(Params(currency): Params<String>, rates: Section<Rates>) -> laravel::Result<Json<Rate>> {
    let rate = cache::remember(&format!("rates:{currency}"), 10.minutes(), async || {
        let response = client::get("{+base}/{currency}")
            .url_parameters([("base", rates.url.as_str()), ("currency", currency.as_str())])
            .retry(3, 200.milliseconds())
            .retry_when(|error, _| !matches!(error, Error::Status(response) if response.status() == 404))
            .await;
        match response {
            Ok(response) => Ok(response.json::<Quote>()?.rate),
            Err(Error::Status(response)) if response.status() == 404 => Err(laravel::abort(404)),
            Err(_) => Err(laravel::abort(503)),
        }
    })
    .await?;
    Ok(Json(Rate { currency, rate }))
}

pub async fn share(Params(currency): Params<String>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let url = url::temporary_signed_route(shared, 30.minutes(), currency)?;
    Ok((StatusCode::CREATED, Json(json!({ "url": url }))))
}

pub async fn shared(currency: Params<String>, rates: Section<Rates>) -> laravel::Result<Json<Rate>> {
    show(currency, rates).await
}
