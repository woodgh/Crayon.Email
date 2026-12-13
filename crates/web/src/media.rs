//! Server-stored inline images for composed mail.
use super::{Api, ApiError, token, work};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use rmail_core::{MAX_MAIL_IMAGE_BYTES, MailCore, Store};
use serde_json::{Value, json};

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route(
            "/api/mail/images",
            post(upload::<S>).layer(DefaultBodyLimit::max(MAX_MAIL_IMAGE_BYTES)),
        )
        .route("/api/media/{token}", get(serve::<S>))
}

fn public_url(headers: &HeaderMap, token: &str) -> Option<String> {
    let host = headers.get(header::HOST)?.to_str().ok()?;
    (!host.is_empty() && !host.contains(['/', '?', '#', ' ', '@']))
        .then(|| format!("https://{host}/api/media/{token}"))
}

async fn upload<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    body: Bytes,
) -> Api<(StatusCode, Json<Value>)> {
    let session = token(&headers)?;
    let data = body.to_vec();
    let id = work(move || Ok(core.upload_mail_image(&session, data)?)).await?;
    let url = public_url(&headers, &id).unwrap_or_else(|| format!("/api/media/{id}"));
    Ok((StatusCode::CREATED, Json(json!({ "url": url }))))
}

async fn serve<S: Store>(
    State(core): State<MailCore<S>>,
    Path(id): Path<String>,
) -> Api<Response> {
    let Some((content_type, data)) = work(move || Ok(core.mail_image(&id)?)).await? else {
        return Err(ApiError(StatusCode::NOT_FOUND, "not_found"));
    };
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CONTENT_SECURITY_POLICY,
                "sandbox; default-src 'none'".to_owned(),
            ),
        ],
        data,
    )
        .into_response())
}
