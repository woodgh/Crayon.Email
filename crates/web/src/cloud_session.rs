//! Opt-in identity bridge. Only the SaaS Worker holds the service credential.
use super::{Api, ApiError, Payload, payload, work};
use axum::{
    Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use rmail_core::{MailCore, SessionToken, Store};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Grant {
    user_id: String,
    email: String,
    session: String,
    link: Option<String>,
}

#[derive(rust_embed::RustEmbed)]
#[folder = "../../cloud/auth/migrations"]
struct AuthMigrations;

fn expected_schema() -> Option<(String, String)> {
    let name = AuthMigrations::iter()
        .filter(|name| name.ends_with(".sql"))
        .max()?;
    let migration = AuthMigrations::get(&name)?;
    Some((
        name.strip_suffix(".sql")?.to_owned(),
        format!("{:x}", Sha256::digest(&migration.data)),
    ))
}

static READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn configured() -> bool {
    std::env::var("CRAYON_GATEWAY_TOKEN").is_ok_and(|v| v.len() >= 32)
}

pub fn ready() -> bool {
    READY.load(std::sync::atomic::Ordering::Acquire)
}

/// Start with the other services. A D1 outage must not interrupt existing SMTP or IMAP.
pub fn start_schema_preparation() {
    if !configured() {
        return;
    }
    tokio::spawn(async {
        let Ok(token) = std::env::var("CRAYON_GATEWAY_TOKEN") else {
            return;
        };
        let Ok(client) = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()
        else {
            return;
        };
        let Some((version, checksum)) = expected_schema() else {
            tracing::error!("Cloud authentication migrations missing");
            return;
        };
        let mut delay = 5;
        loop {
            let result = client
                .post("https://api.crayon.email/internal/schema")
                .bearer_auth(&token)
                .header("X-Crayon-Migration", &version)
                .header("X-Crayon-Checksum", &checksum)
                .send()
                .await;
            if result.is_ok_and(|r| {
                r.status() == StatusCode::NO_CONTENT
                    && r.headers()
                        .get("X-Crayon-Checksum")
                        .and_then(|value| value.to_str().ok())
                        == Some(checksum.as_str())
            }) {
                READY.store(true, std::sync::atomic::Ordering::Release);
                tracing::info!("Cloud authentication schema ready");
                return;
            }
            tracing::warn!("Cloud authentication schema pending; retrying in {delay} seconds");
            tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
            delay = (delay * 2).min(300);
        }
    });
}

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    if configured() {
        Router::new()
            .route("/internal/cloud/session", post(open::<S>))
            .route("/api/account/cloud-link", post(link::<S>))
    } else {
        Router::new()
    }
}

async fn link<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<axum::Json<serde_json::Value>> {
    let session = super::token(&headers)?;
    work(move || {
        let (user_id, ticket) = core.begin_cloud_link(&session)?;
        Ok(axum::Json(
            serde_json::json!({"user_id":user_id,"ticket":ticket.bearer()}),
        ))
    })
    .await
}

async fn open<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: Payload<Grant>,
) -> Api<StatusCode> {
    let deny = || ApiError(StatusCode::FORBIDDEN, "denied");
    let expected = std::env::var("CRAYON_GATEWAY_TOKEN").map_err(|_| deny())?;
    let supplied = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(deny)?;
    if expected.len() < 32
        || !bool::from(
            Sha256::digest(expected.as_bytes()).ct_eq(&Sha256::digest(supplied.as_bytes())),
        )
    {
        return Err(deny());
    }
    if !ready() {
        return Err(ApiError(
            StatusCode::SERVICE_UNAVAILABLE,
            "service_unavailable",
        ));
    }
    let grant = payload(data)?;
    if grant.session.len() != 64 || !grant.session.bytes().all(|v| v.is_ascii_hexdigit()) {
        return Err(deny());
    }
    work(move || {
        core.cloud_session(
            grant.user_id,
            &grant.email,
            SessionToken::from_bearer(grant.session),
            grant.link.map(SessionToken::from_bearer),
        )?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
