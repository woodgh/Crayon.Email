use super::{
    Api,
    request::{Pagination, id, page},
    token, work,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{delete, get},
};
use rmail_core::{DirectoryPage, LoginEvent, MailCore, SessionSummary, Store};

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route(
            "/api/preferences/app-passwords",
            get(apps::<S>).post(create_app::<S>),
        )
        .route(
            "/api/preferences/app-passwords/{id}",
            delete(revoke_app::<S>),
        )
        .route("/api/preferences/login-history", get(history::<S>))
        .route("/api/preferences/sessions", get(list::<S>))
        .route("/api/preferences/sessions/{id}", delete(revoke::<S>))
}

async fn history<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    query: Pagination,
) -> Api<Json<DirectoryPage<LoginEvent>>> {
    let auth = token(&headers)?;
    let page = page(query)?;
    work(move || Ok(Json(core.login_history(&auth, page.after, page.limit)?))).await
}
async fn list<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    query: Pagination,
) -> Api<Json<DirectoryPage<SessionSummary>>> {
    let auth = token(&headers)?;
    let page = page(query)?;
    work(move || Ok(Json(core.active_sessions(&auth, page.after, page.limit)?))).await
}
async fn revoke<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    Path(raw): Path<String>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let id = id(&raw, "invalid_session_id")?;
    work(move || {
        core.revoke_session(&auth, id)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

#[derive(serde::Deserialize)]
struct AppLabel {
    label: String,
}

async fn apps<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Vec<rmail_core::AppPassword>>> {
    let session = token(&headers)?;
    work(move || Ok(Json(core.app_passwords(&session)?))).await
}

async fn create_app<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: super::Payload<AppLabel>,
) -> Api<(StatusCode, Json<serde_json::Value>)> {
    let session = token(&headers)?;
    let label = super::payload(data)?.label;
    work(move || {
        let (id, password) = core.create_app_password(&session, &label)?;
        Ok((
            StatusCode::CREATED,
            Json(serde_json::json!({ "id": id, "password": password })),
        ))
    })
    .await
}

async fn revoke_app<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    Path(raw): Path<String>,
) -> Api<StatusCode> {
    let session = token(&headers)?;
    let id = id(&raw, "invalid_input")?;
    work(move || {
        core.revoke_app_password(&session, id)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
