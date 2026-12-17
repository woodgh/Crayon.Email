//! Self-service sign-up from the sign-in screen. A visitor becomes a tenant that adds and manages
//! its own domains. Sign-up is available after initial setup.
use super::{Api, ApiError, Payload, payload, token, work};
use axum::{
    Json, Router,
    extract::{ConnectInfo, Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use rmail_core::{Error, MailCore, Store};
use serde::Deserialize;
use serde_json::{Value, json};
use std::net::SocketAddr;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Signup {
    claim_secret: Option<String>,
    domain: Option<String>,
    login: String,
    password: String,
}
pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route("/api/domains/{domain}/mailbox-invites", post(issue_invite::<S>))
        .route("/api/mailbox-invites/domain", post(invite_domain::<S>))
        .route("/api/mailbox-invites/redeem", post(redeem_invite::<S>))
        .route("/api/signup", get(state::<S>).post(sign_up::<S>))
        .route("/api/system/storage/reset-users", post(reset_registered_data::<S>))
        .route("/api/system/users/details", get(details::<S>))
        .route("/api/system/users/{id}", axum::routing::put(set_enabled::<S>).delete(delete_user::<S>))
        .route("/api/system/users", get(users::<S>))
}
async fn state<S: Store>(State(core): State<MailCore<S>>) -> Api<Json<Value>> {
    work(move || Ok(Json(json!({ "open": !core.setup_required()? })))).await
}
async fn sign_up<S: Store>(
    State(core): State<MailCore<S>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    data: Payload<Signup>,
) -> Api<(StatusCode, Json<Value>)> {
    let request = payload(data)?;
    let peer = super::request::client_ip(peer.ip(), &headers)?;
    let domain = request.domain.as_deref().or_else(|| request.login.rsplit_once('@').map(|(_, domain)| domain))
        .ok_or(ApiError(StatusCode::BAD_REQUEST, "invalid_domain"))?;
    if !rmail_net::reserve_signup(peer) { return Err(ApiError(StatusCode::TOO_MANY_REQUESTS, "signup_throttled")); }
    // The domain is registered right away; without a claim it stays pending until its TXT verifies.
    let proven = match request.claim_secret.as_deref().filter(|secret| !secret.is_empty()) {
        Some(secret) => super::domain_claim::verify(domain, Some(secret)).await.is_ok(),
        None => false,
    };
    work(move || {
        let tenant = rmail_net::reserved_signup_attempt(|| {
            core.sign_up_with_domain(&request.login, &request.password, request.domain.as_deref(), proven)
        })
        .map_err(|error| match error {
            rmail_net::PasswordAttemptError::Throttled => {
                ApiError(StatusCode::TOO_MANY_REQUESTS, "signup_throttled")
            }
            rmail_net::PasswordAttemptError::Core(Error::Denied) => {
                ApiError(StatusCode::FORBIDDEN, "signup_closed")
            }
            rmail_net::PasswordAttemptError::Core(Error::Conflict) => {
                ApiError(StatusCode::CONFLICT, "account_exists")
            }
            rmail_net::PasswordAttemptError::Core(Error::DomainClaimRequired) => {
                ApiError(StatusCode::FORBIDDEN, "domainClaimTaken")
            }
            rmail_net::PasswordAttemptError::Core(other) => other.into(),
        })?;
        Ok((StatusCode::CREATED, Json(json!({ "id": tenant }))))
    })
    .await
}
async fn details<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<Json<Vec<rmail_core::RegisteredUser>>> {
    let session = token(&headers)?;
    work(move || Ok(Json(core.registered_user_details(&session)?))).await
}
#[derive(Deserialize)]
struct UserState { enabled: bool }
async fn set_enabled<S: Store>(State(core): State<MailCore<S>>, Path(id): Path<i64>, headers: HeaderMap, data: Payload<UserState>) -> Api<()> {
    let session = token(&headers)?;
    let state = payload(data)?;
    work(move || Ok(core.manage_registered_user(&session, id, Some(state.enabled))?)).await
}
async fn reset_registered_data<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<()> {
    let session = token(&headers)?;
    work(move || Ok(core.reset_registered_data(&session)?)).await
}
async fn delete_user<S: Store>(State(core): State<MailCore<S>>, Path(id): Path<i64>, headers: HeaderMap) -> Api<()> {
    let session = token(&headers)?;
    work(move || Ok(core.manage_registered_user(&session, id, None)?)).await
}
async fn users<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Vec<String>>> {
    let session = token(&headers)?;
    work(move || Ok(Json(core.registered_users(&session)?))).await
}
async fn issue_invite<S: Store>(
    State(core): State<MailCore<S>>, Path(domain): Path<i64>, headers: HeaderMap,
) -> Api<Json<Value>> {
    let session = token(&headers)?;
    work(move || Ok(Json(json!({ "token": core.issue_mailbox_invite(&session, domain)?.bearer() })))).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InviteLookup {
    token: String,
}

async fn invite_domain<S: Store>(
    State(core): State<MailCore<S>>,
    data: Payload<InviteLookup>,
) -> Api<Json<Value>> {
    let invite = rmail_core::SessionToken::from_bearer(payload(data)?.token);
    work(move || {
        let domain = core.mailbox_invite_domain(&invite).map_err(|error| match error {
            Error::Missing | Error::Denied => ApiError(StatusCode::NOT_FOUND, "inviteUnavailable"),
            other => other.into(),
        })?;
        Ok(Json(json!({ "domain": domain })))
    }).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MailboxInvite { token: String, local: String, password: String }

async fn redeem_invite<S: Store>(
    State(core): State<MailCore<S>>, ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap, data: Payload<MailboxInvite>,
) -> Api<Json<Value>> {
    let request = payload(data)?;
    work(move || {
        let peer = super::request::client_ip(peer.ip(), &headers)?;
    let invite = rmail_core::SessionToken::from_bearer(request.token);
        let address = rmail_net::signup_attempt(peer, || {
            core.redeem_mailbox_invite(&invite, &request.local, &request.password)
        }).map_err(|error| match error {
            rmail_net::PasswordAttemptError::Throttled => ApiError(StatusCode::TOO_MANY_REQUESTS, "signup_throttled"),
            rmail_net::PasswordAttemptError::Core(Error::Missing) => ApiError(StatusCode::NOT_FOUND, "inviteUnavailable"),
            rmail_net::PasswordAttemptError::Core(Error::Conflict) => ApiError(StatusCode::CONFLICT, "account_exists"),
            rmail_net::PasswordAttemptError::Core(other) => other.into(),
        })?;
        Ok(Json(json!({ "address": address })))
    }).await
}
