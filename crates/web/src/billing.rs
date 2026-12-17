use super::{Api, ApiError, token, work};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use rmail_core::{MailCore, Store};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

const BASE: &str = "https://api.polar.sh/v1";
struct Billing {
    http: reqwest::Client,
    token: String,
    product: String,
    customer: String,
    email: String,
}

fn unavailable() -> ApiError {
    ApiError(StatusCode::SERVICE_UNAVAILABLE, "billingUnavailable")
}

impl Billing {
    async fn load<S: Store>(core: MailCore<S>, headers: HeaderMap) -> Api<Self> {
        let session = token(&headers)?;
        let (customer, email) = work(move || Ok(core.billing_customer(&session)?)).await?;
        let config = |key| {
            std::env::var(key)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(unavailable)
        };
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|_| unavailable())?,
            token: config("POLAR_ACCESS_TOKEN")?,
            product: config("POLAR_PRODUCT_ID")?,
            customer,
            email,
        })
    }

    async fn paid(&self) -> Api<bool> {
        #[derive(Deserialize)]
        struct Subscription {
            product_id: String,
        }
        #[derive(Deserialize)]
        struct CustomerState {
            active_subscriptions: Vec<Subscription>,
        }
        let response = self
            .http
            .get(format!("{BASE}/customers/external/{}/state", self.customer))
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|_| unavailable())?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(false);
        }
        let state: CustomerState = response
            .error_for_status()
            .map_err(|_| unavailable())?
            .json()
            .await
            .map_err(|_| unavailable())?;
        Ok(state
            .active_subscriptions
            .iter()
            .any(|s| s.product_id == self.product))
    }
}

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route("/api/account/subscription", get(state::<S>))
        .route("/api/account/subscription/session", post(session::<S>))
}

async fn state<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<Json<Value>> {
    Ok(Json(
        json!({"paid": Billing::load(core, headers).await?.paid().await?}),
    ))
}

async fn session<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Value>> {
    let billing = Billing::load(core, headers).await?;
    let (path, field, body) = if billing.paid().await? {
        (
            "customer-sessions/",
            "customer_portal_url",
            json!({"external_customer_id": billing.customer}),
        )
    } else {
        (
            "checkouts/",
            "url",
            json!({"external_customer_id": billing.customer, "customer_email": billing.email,
            "products": [billing.product]}),
        )
    };
    let result: Value = billing
        .http
        .post(format!("{BASE}/{path}"))
        .bearer_auth(&billing.token)
        .json(&body)
        .send()
        .await
        .map_err(|_| unavailable())?
        .error_for_status()
        .map_err(|_| unavailable())?
        .json()
        .await
        .map_err(|_| unavailable())?;
    let url = result[field]
        .as_str()
        .and_then(|s| reqwest::Url::parse(s).ok())
        .filter(|u| u.scheme() == "https" && u.host_str().is_some())
        .ok_or_else(unavailable)?;
    Ok(Json(json!({"url":url.as_str()})))
}
