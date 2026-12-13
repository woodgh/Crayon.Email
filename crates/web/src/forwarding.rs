use super::{Api, Payload, payload, token, work};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    routing::{delete, get, post},
};
use rmail_core::{Destination, MailCore, Store};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    address: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Confirmation {
    code: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    account: Option<i64>,
}

async fn enable<S: Store>(
    State(core): State<MailCore<S>>, Query(scope): Query<Scope>,
    headers: HeaderMap,
    data: Payload<Request>,
) -> Api<StatusCode> {
    let session = token(&headers)?;
    let address = payload(data)?.address;
    work(move || {
        core.set_forward_route_for(&session, scope.account, Some(address))?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn disable<S: Store>(State(core): State<MailCore<S>>, Query(scope): Query<Scope>, headers: HeaderMap) -> Api<StatusCode> {
    let session = token(&headers)?;
    work(move || {
        core.set_forward_route_for(&session, scope.account, None)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route(
            "/api/mail/forward-destination",
            get(read::<S>).post(request::<S>).delete(clear::<S>),
        )
        .route(
            "/api/mail/forward-destination/active",
            post(enable::<S>).delete(disable::<S>),
        )
        .route("/api/mail/forward-destination/pending", delete(cancel::<S>))
        .route("/api/mail/forward-destination/confirm", post(confirm::<S>))
}

async fn read<S: Store>(
    State(core): State<MailCore<S>>, Query(scope): Query<Scope>,
    headers: HeaderMap,
) -> Api<Json<Destination>> {
    let session = token(&headers)?;
    work(move || Ok(Json(core.destination_for(&session, scope.account)?))).await
}

async fn request<S: Store>(
    State(core): State<MailCore<S>>, Query(scope): Query<Scope>,
    headers: HeaderMap,
    data: Payload<Request>,
) -> Api<StatusCode> {
    let session = token(&headers)?;
    let data = payload(data)?;
    work(move || {
        core.request_destination_for(&session, scope.account, &data.address).map_err(|error| match error {
            rmail_core::Error::Conflict => super::ApiError(StatusCode::CONFLICT, "forwardRequestConflict"),
            other => other.into(),
        })?;
        Ok(StatusCode::ACCEPTED)
    })
    .await
}

async fn confirm<S: Store>(
    State(core): State<MailCore<S>>, Query(scope): Query<Scope>,
    headers: HeaderMap,
    data: Payload<Confirmation>,
) -> Api<StatusCode> {
    let session = token(&headers)?;
    let data = payload(data)?;
    work(move || {
        core.confirm_destination_for(&session, scope.account, data.code)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

async fn cancel<S: Store>(
    State(core): State<MailCore<S>>, Query(scope): Query<Scope>,
    headers: HeaderMap,
    data: Payload<Request>,
) -> Api<StatusCode> {
    let session = token(&headers)?;
    let address = payload(data)?.address;
    work(move || {
        core.cancel_destination_request_for(&session, scope.account, address)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

async fn clear<S: Store>(State(core): State<MailCore<S>>, Query(scope): Query<Scope>, headers: HeaderMap) -> Api<StatusCode> {
    let session = token(&headers)?;
    work(move || {
        core.clear_destination_for(&session, scope.account)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
