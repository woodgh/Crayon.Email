use super::ApiError;
use axum::{
    Router,
    extract::Path,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../frontend/dist"]
struct Dashboard;

fn asset(path: &str, mime: &'static str) -> Response {
    let Some(file) = Dashboard::get(path) else {
        return ApiError(StatusCode::NOT_FOUND, "not_found").into_response();
    };
    let local_policy = "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; connect-src 'self'; img-src 'self'; frame-src 'self'; frame-ancestors 'none'; form-action 'self'; base-uri 'none'";
    let policy = if super::cloud_session::configured() && path == "index.html" {
        local_policy.replace("connect-src 'self'", "connect-src 'self' https://api.crayon.email")
            .replace("img-src 'self'", "img-src 'self' https://api.crayon.email")
            .replace("form-action 'self'", "form-action 'self' https://api.crayon.email")
            .replace("frame-src 'self'", "frame-src 'self' https://api.crayon.email")
    } else { local_policy.to_owned() };
    ([(header::CONTENT_TYPE,mime),(header::CONTENT_SECURITY_POLICY,&policy)],file.data.into_owned()).into_response()
}

async fn dashboard() -> Response {
    asset("index.html", "text/html; charset=utf-8")
}

async fn ad_frame() -> Response {
    let policy = "sandbox allow-scripts; default-src 'none'; script-src https://pagead2.googlesyndication.com; frame-src https://*.googlesyndication.com https://*.doubleclick.net; connect-src https://*.googlesyndication.com https://*.doubleclick.net; img-src https://*.googlesyndication.com https://*.doubleclick.net; style-src 'unsafe-inline'; frame-ancestors 'self'; base-uri 'none'; form-action 'none'";
    ad_document(include_str!("adsense.html"), policy)
}

async fn kakao_ad_frame() -> Response {
    let policy = "sandbox allow-scripts allow-popups allow-popups-to-escape-sandbox; default-src 'none'; script-src https://t1.kakaocdn.net https://display.ad.daum.net; frame-src https://*.daum.net https://*.kakao.com; connect-src https://*.daum.net https://*.kakao.com https://t1.kakaocdn.net; img-src https://*.kakaocdn.net https://*.daum.net https://*.kakao.com; style-src 'unsafe-inline'; frame-ancestors 'self'; base-uri 'none'; form-action 'none'";
    ad_document(include_str!("kakao_ad.html"), policy)
}

fn ad_document(html: &'static str, policy: &'static str) -> Response {
    ([
        (header::CONTENT_TYPE, "text/html; charset=utf-8"),
        (header::CONTENT_SECURITY_POLICY, policy),
        (header::REFERRER_POLICY, "no-referrer"),
    ], html).into_response()
}

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/", get(dashboard))
        .route("/ads/frame", get(ad_frame))
        .route("/ads/kakao", get(kakao_ad_frame))
        .route("/favicon.ico", get(|| async { asset("favicon.ico", "image/x-icon") }))
        .route("/dashboard", get(dashboard))
        .route("/dashboard/", get(dashboard))
        // 정책 문서와 결제 복귀 페이지는 화면이 주소를 보고 고른다.
        .route("/privacy", get(dashboard))
        .route("/terms", get(dashboard))
        .route("/security", get(dashboard))
        .route("/return", get(dashboard))
        .route("/return/", get(dashboard))
        .route("/success", get(dashboard))
        .route("/success/", get(dashboard))
        .route(
            "/assets/{name}",
            get(|Path(name): Path<String>| async move {
                let mime = if name.ends_with(".js") {
                    "text/javascript; charset=utf-8"
                } else if name.ends_with(".css") {
                    "text/css; charset=utf-8"
                } else if name.ends_with(".woff2") {
                    "font/woff2"
                } else if name == "D2Coding-OFL.txt" {
                    "text/plain; charset=utf-8"
                } else if name.ends_with(".svg") {
                    "image/svg+xml"
                } else if name.ends_with(".png") {
                    "image/png"
                } else {
                    return ApiError(StatusCode::NOT_FOUND, "not_found").into_response();
                };
                asset(&format!("assets/{name}"), mime)
            }),
        )
}
