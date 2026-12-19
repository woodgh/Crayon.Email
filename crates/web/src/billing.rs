use super::{Api, ApiError, token, work};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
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
        let (customer, email, saved) = work(move || {
            let (customer, email) = core.billing_customer(&session)?;
            Ok((customer, email, core.billing_settings()?))
        })
        .await?;
        // Credentials saved in settings win; the environment is the fallback for older deployments.
        let (token, product) = match saved {
            Some(s) => (s.access_token, s.product_id),
            None => environment().ok_or_else(unavailable)?,
        };
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|_| unavailable())?,
            token,
            product,
            customer,
            email,
        })
    }

    /// The customer's state at Polar, or `None` when they have never checked out.
    async fn customer_state(&self) -> Api<Option<CustomerState>> {
        let response = self
            .http
            .get(format!("{BASE}/customers/external/{}/state", self.customer))
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|_| unavailable())?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        response
            .error_for_status()
            .map_err(|_| unavailable())?
            .json()
            .await
            .map(Some)
            .map_err(|_| unavailable())
    }

    fn plan<'a>(&self, state: Option<&'a CustomerState>) -> Option<&'a ActiveSubscription> {
        state?
            .active_subscriptions
            .iter()
            .find(|s| s.product_id == self.product)
    }

    async fn paid(&self) -> Api<bool> {
        Ok(self.plan(self.customer_state().await?.as_ref()).is_some())
    }

    /// The customer's latest orders, newest first.
    async fn orders(&self, customer: &str) -> Api<Vec<Value>> {
        #[derive(Deserialize)]
        struct Product {
            name: String,
        }
        #[derive(Deserialize)]
        struct Order {
            created_at: String,
            status: String,
            total_amount: i64,
            currency: String,
            billing_reason: String,
            #[serde(default)]
            description: Option<String>,
            #[serde(default)]
            product: Option<Product>,
        }
        #[derive(Deserialize)]
        struct Page {
            items: Vec<Order>,
        }
        let page: Page = self
            .http
            .get(format!("{BASE}/orders/"))
            .query(&[
                ("customer_id", customer),
                ("limit", "20"),
                ("sorting", "-created_at"),
            ])
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|_| unavailable())?
            .error_for_status()
            .map_err(|_| unavailable())?
            .json()
            .await
            .map_err(|_| unavailable())?;
        Ok(page
            .items
            .into_iter()
            .map(|o| {
                let name = o
                    .product
                    .map(|p| p.name)
                    .or(o.description)
                    .unwrap_or_default();
                json!({"created_at": o.created_at, "status": o.status, "amount": o.total_amount,
                    "currency": o.currency, "reason": o.billing_reason, "name": name})
            })
            .collect())
    }
}

#[derive(Deserialize)]
struct ActiveSubscription {
    product_id: String,
    status: String,
    amount: i64,
    currency: String,
    recurring_interval: String,
    current_period_end: Option<String>,
    #[serde(default)]
    cancel_at_period_end: bool,
    started_at: Option<String>,
}

#[derive(Deserialize)]
struct CustomerState {
    id: String,
    active_subscriptions: Vec<ActiveSubscription>,
}

/// `POLAR_ACCESS_TOKEN` and `POLAR_PRODUCT_ID` from the environment, when both are set.
fn environment() -> Option<(String, String)> {
    let read = |key| {
        std::env::var(key)
            .ok()
            .filter(|v: &String| !v.trim().is_empty())
    };
    Some((read("POLAR_ACCESS_TOKEN")?, read("POLAR_PRODUCT_ID")?))
}

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route("/api/account/subscription", get(state::<S>))
        .route("/api/account/subscription/session", post(session::<S>))
        .route(
            "/api/system/billing/secret", axum::routing::post(reveal_saved::<S>),
        )
        .route(
            "/api/system/billing",
            get(settings::<S>).put(save::<S>).delete(clear::<S>),
        )
}

async fn reveal_saved<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<axum::response::Response> {
    let session = super::token(&headers)?;
    work(move || {
        rmail_core::require(core.is_server_admin(&session)?)?;
        let saved = core.billing_settings()?.ok_or(rmail_core::Error::Missing)?;
        Ok(super::secret_response(saved.access_token))
    }).await
}

async fn settings<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Value>> {
    let session = token(&headers)?;
    let view = work(move || Ok(core.billing_settings_view(&session)?)).await?;
    Ok(Json(
        json!({"token_saved": view.token_saved, "product_id": view.product_id,
        "from_environment": !view.token_saved && environment().is_some()}),
    ))
}

#[derive(Deserialize)]
struct SaveBilling {
    #[serde(default)]
    access_token: Option<String>,
    product_id: String,
}

async fn save<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    Json(body): Json<SaveBilling>,
) -> Api<StatusCode> {
    let session = token(&headers)?;
    work(move || {
        Ok(core.set_billing_settings(&session, body.access_token.as_deref(), &body.product_id)?)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn clear<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<StatusCode> {
    let session = token(&headers)?;
    work(move || Ok(core.clear_billing_settings(&session)?)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The plan, the active subscription and the payment history for the settings screen.
/// `orders` is null when the history alone could not be read.
async fn state<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<Json<Value>> {
    let billing = Billing::load(core, headers).await?;
    let state = billing.customer_state().await?;
    let subscription = billing.plan(state.as_ref()).map(|s| {
        json!({"status": s.status, "amount": s.amount, "currency": s.currency,
            "interval": s.recurring_interval, "current_period_end": s.current_period_end,
            "cancel_at_period_end": s.cancel_at_period_end, "started_at": s.started_at})
    });
    let orders = match &state {
        Some(customer) => billing.orders(&customer.id).await.ok(),
        None => Some(Vec::new()),
    };
    Ok(Json(
        json!({"paid": subscription.is_some(), "subscription": subscription, "orders": orders}),
    ))
}

fn origin(headers: &HeaderMap) -> Option<String> {
    let host = headers.get(header::HOST)?.to_str().ok()?;
    (!host.is_empty() && !host.contains(['/', '?', '#', ' ', '@']))
        .then(|| format!("https://{host}"))
}

async fn session<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Value>> {
    let base = origin(&headers);
    let billing = Billing::load(core, headers).await?;
    let (path, field, body) = if billing.paid().await? {
        let mut body = json!({"external_customer_id": billing.customer});
        if let Some(root) = base {
            body["return_url"] = json!(format!("{root}/return"));
        }
        ("customer-sessions/", "customer_portal_url", body)
    } else {
        let mut body = json!({
            "external_customer_id": billing.customer,
            "customer_email": billing.email,
            "products": [billing.product],
        });
        if let Some(root) = base {
            body["success_url"] = json!(format!("{root}/success?checkout_id={{CHECKOUT_ID}}"));
            body["return_url"] = json!(format!("{root}/return"));
        }
        ("checkouts/", "url", body)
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
