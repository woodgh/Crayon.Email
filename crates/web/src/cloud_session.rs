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
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::{OnceLock, RwLock},
};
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

static TOKEN_FILE: OnceLock<PathBuf> = OnceLock::new();
static SAVED: RwLock<Option<String>> = RwLock::new(None);

fn environment_token() -> Option<String> {
    std::env::var("CRAYON_GATEWAY_TOKEN")
        .ok()
        .filter(|v| v.len() >= 32)
}

fn credential() -> Option<String> {
    environment_token().or_else(|| SAVED.read().unwrap().clone())
}

pub fn configured() -> bool {
    credential().is_some()
}

pub fn ready() -> bool {
    READY.load(std::sync::atomic::Ordering::Acquire)
}

/// Start with the other services. A D1 outage must not interrupt existing SMTP or IMAP.
async fn verify_schema(token: &str) -> bool {
    let Some((version, checksum)) = expected_schema() else {
        return false;
    };
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        return false;
    };
    client
        .post("https://api.crayon.email/internal/schema")
        .bearer_auth(token)
        .header("X-Crayon-Migration", version)
        .header("X-Crayon-Checksum", &checksum)
        .send()
        .await
        .is_ok_and(|r| {
            r.status() == StatusCode::NO_CONTENT
                && r.headers()
                    .get("X-Crayon-Checksum")
                    .and_then(|v| v.to_str().ok())
                    == Some(checksum.as_str())
        })
}

pub fn start_schema_preparation(data: &Path) -> std::io::Result<()> {
    let path = TOKEN_FILE.get_or_init(|| data.join("database/cloud-gateway.secret"));
    match std::fs::read_to_string(path) {
        Ok(value) => *SAVED.write().unwrap() = Some(value),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(e),
    }
    let Some(token) = credential() else {
        return Ok(());
    };
    tokio::spawn(async move {
        let mut delay = 5;
        loop {
            if credential().as_ref() != Some(&token) {
                return;
            }
            if verify_schema(&token).await {
                READY.store(true, std::sync::atomic::Ordering::Release);
                tracing::info!("Cloud authentication schema ready");
                return;
            }
            tracing::warn!("Cloud authentication schema pending; retrying in {delay} seconds");
            tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
            delay = (delay * 2).min(300);
        }
    });
    Ok(())
}

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route("/api/system/cloud-gateway/secret", post(reveal_saved::<S>))
        .route("/internal/cloud/session", post(open::<S>))
        .route("/api/account/cloud-link", post(link::<S>))
        .route(
            "/api/system/cloud-gateway",
            axum::routing::get(status::<S>).put(save::<S>),
        )
}

async fn admin<S: Store>(core: MailCore<S>, headers: &HeaderMap) -> Api<()> {
    let session = super::token(headers)?;
    work(move || {
        if core.is_server_admin(&session)? {
            Ok(())
        } else {
            Err(ApiError(StatusCode::FORBIDDEN, "denied"))
        }
    })
    .await
}

async fn reveal_saved<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<axum::response::Response> {
    admin(core, &headers).await?;
    let saved = SAVED.read().unwrap().clone().ok_or(ApiError(StatusCode::NOT_FOUND, "not_found"))?;
    Ok(super::secret_response(saved))
}

async fn status<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<axum::Json<serde_json::Value>> {
    admin(core, &headers).await?;
    Ok(axum::Json(
        serde_json::json!({"configured":configured(),"ready":ready(),"environment":environment_token().is_some()}),
    ))
}

#[derive(Deserialize)]
struct GatewayInput {
    token: String,
}

async fn save<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: Payload<GatewayInput>,
) -> Api<StatusCode> {
    admin(core, &headers).await?;
    if environment_token().is_some() {
        return Err(ApiError(StatusCode::CONFLICT, "conflict"));
    }
    let token = payload(data)?.token;
    if !(32..=512).contains(&token.len()) || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid"));
    }
    if !verify_schema(&token).await {
        return Err(ApiError(StatusCode::BAD_GATEWAY, "gatewayVerifyFailed"));
    }
    let unavailable = || ApiError(StatusCode::SERVICE_UNAVAILABLE, "service_unavailable");
    let path = TOKEN_FILE.get().ok_or_else(unavailable)?;
    let mut saved = SAVED.write().unwrap();
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().ok_or_else(unavailable)?)
        .map_err(|_| unavailable())?;
    temp.write_all(token.as_bytes())
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|_| unavailable())?;
    temp.persist(path).map_err(|_| unavailable())?;
    *saved = Some(token);
    READY.store(true, std::sync::atomic::Ordering::Release);
    Ok(StatusCode::NO_CONTENT)
}

async fn link<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<axum::Json<serde_json::Value>> {
    if !ready() {
        return Err(ApiError(
            StatusCode::SERVICE_UNAVAILABLE,
            "service_unavailable",
        ));
    }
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
    let expected = credential().ok_or_else(deny)?;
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
