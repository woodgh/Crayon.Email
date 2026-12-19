//! OpenID Connect sign-in (authorization code flow with PKCE).
//!
//! The ID token comes straight from the provider's token endpoint over verified TLS,
//! which OpenID Connect Core 3.1.3.7 accepts in place of checking its signature.
//! Issuer, audience, expiry and nonce are still checked.
use super::request::id;
use super::{Api, ApiError, COOKIE, Payload, payload, token, work};
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{Path, Query, State},
    http::{HeaderMap, Method, Request, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::{delete, get},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hyper_rustls::HttpsConnectorBuilder;
use hyper_util::{client::legacy::Client, rt::TokioExecutor};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use rmail_core::{MailCore, SessionToken, SsoChoice, SsoProviderView, Store};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Binds the provider's redirect back to the browser that started it.
pub(super) const APPLE: &str = "https://appleid.apple.com";
pub(super) const CALLBACK_PATH: &str = "/api/sso/callback";
const GOOGLE_CALLBACK_PATH: &str = "/auth/google/callback";
const GITHUB: &str = "https://github.com";
const STATE_COOKIE: &str = "__Host-rmail-sso";
const PENDING_TTL: Duration = Duration::from_secs(600);

/// One sign-in waiting for the provider to redirect back, keyed by `state`.
struct Pending {
    provider: i64,
    issuer: String,
    token_endpoint: String,
    redirect_uri: String,
    nonce: String,
    verifier: String,
    started: Instant,
}
static PENDING: LazyLock<Mutex<HashMap<String, Pending>>> = LazyLock::new(Mutex::default);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewProvider {
    name: String,
    issuer: String,
    client_id: String,
    client_secret: String,
}
#[derive(Deserialize)]
struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}
#[derive(Deserialize)]
struct Discovery {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
}

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route("/api/sso", get(choices::<S>))
        .route("/api/sso/{provider}/start", get(start::<S>))
        .route("/api/auth/{provider}/start", get(start::<S>))
        .route(GOOGLE_CALLBACK_PATH, get(callback::<S>))
        .route(CALLBACK_PATH, get(callback::<S>).post(apple_callback::<S>))
        .route("/api/system/sso", get(settings::<S>).post(add::<S>))
        .route("/api/system/sso/{provider}/secret", axum::routing::post(reveal_secret::<S>))
        .route("/api/system/sso/{provider}", delete(remove::<S>))
}

async fn choices<S: Store>(State(core): State<MailCore<S>>) -> Api<Json<Vec<SsoChoice>>> {
    work(move || Ok(Json(core.sso_choices()?))).await
}

/// The address the provider must redirect to, as seen by this browser.
fn redirect_uri(headers: &HeaderMap, path: &str) -> Option<String> {
    let host = headers.get(header::HOST)?.to_str().ok()?;
    (!host.is_empty() && !host.contains(['/', '?', '#', ' ', '@']))
        .then(|| format!("https://{host}{path}"))
}

fn random() -> String {
    SessionToken::generate().bearer().to_owned()
}

/// Sends the browser back to the sign-in screen with an error code it can show.
fn fail(code: &str) -> Response {
    (
        StatusCode::SEE_OTHER,
        [
            (header::LOCATION, format!("/?sso_error={code}")),
            (header::SET_COOKIE, clear_state_cookie()),
        ],
    )
        .into_response()
}
fn clear_state_cookie() -> String {
    format!("{STATE_COOKIE}=; Max-Age=0; Path=/; Secure; HttpOnly; SameSite=Lax")
}

pub(super) type HttpsClient = Client<hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>, Body>;

pub(super) fn https_client() -> Option<HttpsClient> {
    let connector = HttpsConnectorBuilder::new()
        .try_with_platform_verifier()
        .ok()?
        .https_only()
        .enable_http1()
        .build();
    Some(Client::builder(TokioExecutor::new()).build(connector))
}

/// Sends one request to the provider and parses a JSON reply of at most 64 KiB.
pub(super) async fn fetch_json<T: serde::de::DeserializeOwned>(request: Request<Body>) -> Option<T> {
    fetch_json_with(&https_client()?, request).await
}

pub(super) async fn fetch_json_with<T: serde::de::DeserializeOwned>(client: &HttpsClient, request: Request<Body>) -> Option<T> {
    let reply = tokio::time::timeout(Duration::from_secs(10), client.request(request))
        .await
        .ok()?
        .ok()?;
    if !reply.status().is_success() {
        return None;
    }
    let bytes = to_bytes(Body::new(reply.into_body()), 65536).await.ok()?;
    serde_json::from_slice(&bytes).ok()
}

async fn discover(issuer: &str) -> Option<Discovery> {
    if issuer == GITHUB {
        return Some(Discovery {
            issuer: GITHUB.into(),
            authorization_endpoint: "https://github.com/login/oauth/authorize".into(),
            token_endpoint: "https://github.com/login/oauth/access_token".into(),
        });
    }
    let uri: Uri = format!("{issuer}/.well-known/openid-configuration")
        .parse()
        .ok()?;
    let request = Request::get(uri)
        .header(header::ACCEPT, "application/json")
        .body(Body::empty())
        .ok()?;
    let found: Discovery = fetch_json(request).await?;
    // The document must describe the configured issuer and keep both endpoints on HTTPS.
    (found.issuer.trim_end_matches('/') == issuer
        && found.authorization_endpoint.starts_with("https://")
        && found.token_endpoint.starts_with("https://"))
    .then_some(found)
}

fn encode(value: &str) -> String {
    utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
}

async fn start<S: Store>(
    State(core): State<MailCore<S>>,
    Path(provider): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Ok(provider) = id(&provider, "invalid_provider_id") else {
        return fail("sso_failed");
    };
    let Ok(settings) = work(move || Ok(core.sso_provider(provider)?)).await else {
        return fail("sso_failed");
    };
    if super::cloud_session::configured() && settings.issuer == "https://accounts.google.com" { return fail("sso_failed"); }
    let path = if settings.issuer == "https://accounts.google.com" { GOOGLE_CALLBACK_PATH } else { CALLBACK_PATH };
    let Some(redirect_uri) = redirect_uri(&headers, path) else {
        return fail("sso_failed");
    };
    let Some(found) = discover(&settings.issuer).await else {
        return fail("sso_unreachable");
    };
    let (state, nonce, verifier) = (random(), random(), random());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let separator = if found.authorization_endpoint.contains('?') { '&' } else { '?' };
    let apple = settings.issuer == APPLE;
    let same_site = if apple { "None" } else { "Lax" };
    let pkce = if apple { String::new() } else { format!("&code_challenge={challenge}&code_challenge_method=S256") };
    let scope = if apple { format!("email&response_mode=form_post&nonce={nonce}") } else if settings.issuer == GITHUB { "user%3Aemail".into() } else { format!("openid%20email&nonce={nonce}") };
    let location = format!(
        "{}{separator}response_type=code&client_id={}&redirect_uri={}&scope={scope}&state={state}{pkce}",
        found.authorization_endpoint,
        encode(&settings.client_id),
        encode(&redirect_uri),
    );
    {
        let Ok(mut pending) = PENDING.lock() else {
            return fail("sso_failed");
        };
        pending.retain(|_, p| p.started.elapsed() < PENDING_TTL);
        if pending.len() >= 1024 {
            return fail("sso_busy");
        }
        pending.insert(
            state.clone(),
            Pending {
                provider,
                issuer: settings.issuer,
                token_endpoint: found.token_endpoint,
                redirect_uri,
                nonce,
                verifier,
                started: Instant::now(),
            },
        );
    }
    (
        StatusCode::SEE_OTHER,
        [
            (header::LOCATION, location),
            (
                header::SET_COOKIE,
                format!(
                    "{STATE_COOKIE}={state}; Max-Age=600; Path=/; Secure; HttpOnly; SameSite={same_site}"
                ),
            ),
        ],
    )
        .into_response()
}

fn state_cookie(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|pair| pair.trim().strip_prefix(STATE_COOKIE)?.strip_prefix('='))
}

/// Reads the ID token's claims. The token came from the token endpoint over TLS.
fn claims(id_token: &str) -> Option<Value> {
    let mut parts = id_token.split('.');
    let (_header, body) = (parts.next()?, parts.next()?);
    parts.next()?;
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(body.trim_end_matches('=')).ok()?).ok()
}

/// Checks the claims for this sign-in and returns the verified e-mail address.
fn verified_email(claims: &Value, pending: &Pending, client_id: &str) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    let audience_ok = match &claims["aud"] {
        Value::String(aud) => aud == client_id,
        Value::Array(list) => {
            list.iter().any(|a| a == client_id)
                && (list.len() == 1 || claims["azp"].as_str() == Some(client_id))
        }
        _ => false,
    };
    let fresh = claims["exp"].as_i64().is_some_and(|exp| exp > now - 60);
    let google = pending.issuer == "https://accounts.google.com";
    let issuer = claims["iss"].as_str().map(|i| i.trim_end_matches('/'));
    let issuer_ok = issuer == Some(&pending.issuer) || (google && issuer == Some("accounts.google.com"));
    if google {
        let email = claims["email"].as_str()?;
        let hosted = claims["hd"].as_str().is_some_and(|domain| !domain.is_empty());
        if claims["email_verified"].as_bool() != Some(true)
            || !(email.to_ascii_lowercase().ends_with("@gmail.com") || hosted) {
            return None;
        }
    }
    let nonce_ok = claims["nonce"].as_str() == Some(&pending.nonce);
    // Sign-in is matched to an account by e-mail address, so the provider must say the
    // address is verified. A missing or unreadable claim is refused: some providers let
    // users set any address without proving they own it.
    let email_ok = claims["email_verified"]
        .as_bool()
        .or_else(|| claims["email_verified"].as_str().map(|s| s == "true"))
        .unwrap_or(false);
    (audience_ok && fresh && issuer_ok && nonce_ok && email_ok)
        .then(|| claims["email"].as_str().map(str::to_owned))
        .flatten()
}

#[derive(Deserialize)]
struct GithubEmail {
    email: String,
    primary: bool,
    verified: bool,
}

async fn github_email(tokens: &Value) -> Option<String> {
    let token = tokens["access_token"].as_str()?;
    let request = Request::get("https://api.github.com/user/emails?per_page=100")
        .header(header::USER_AGENT, "Berry-Mail")
        .header(header::ACCEPT, "application/vnd.github+json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty()).ok()?;
    fetch_json::<Vec<GithubEmail>>(request).await?.into_iter()
        .find(|email| email.primary && email.verified).map(|email| email.email)
}

async fn callback<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    Query(reply): Query<Callback>,
) -> Response {
    finish(core, headers, reply, false).await
}

async fn apple_callback<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    axum::Form(reply): axum::Form<Callback>,
) -> Response {
    finish(core, headers, reply, true).await
}

async fn finish<S: Store>(core: MailCore<S>, headers: HeaderMap, reply: Callback, apple_post: bool) -> Response {
    let Some(state) = reply.state else {
        return fail("sso_failed");
    };
    // The state must belong to this browser and be used once.
    if state_cookie(&headers) != Some(state.as_str()) {
        return fail("sso_expired");
    }
    let Some(pending) = PENDING
        .lock()
        .ok()
        .and_then(|mut p| p.remove(&state))
        .filter(|p| p.started.elapsed() < PENDING_TTL)
    else {
        return fail("sso_expired");
    };
    if super::cloud_session::configured() && pending.issuer == "https://accounts.google.com" { return fail("sso_failed"); }
    if apple_post != (pending.issuer == APPLE) { return fail("sso_failed"); }
    if reply.error.is_some() {
        return fail("sso_cancelled");
    }
    let Some(code) = reply.code else {
        return fail("sso_failed");
    };
    let reader = core.clone();
    let provider = pending.provider;
    let Ok(settings) = work(move || Ok(reader.sso_provider(provider)?)).await else {
        return fail("sso_failed");
    };
    let mut form = format!(
        "grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&client_secret={}",
        encode(&code),
        encode(&pending.redirect_uri),
        encode(&settings.client_id),
        encode(&settings.client_secret),
    );
    if !apple_post { form.push_str(&format!("&code_verifier={}", encode(&pending.verifier))); }
    let Ok(uri) = pending.token_endpoint.parse::<Uri>() else {
        return fail("sso_failed");
    };
    let Ok(request) = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::ACCEPT, "application/json")
        .body(Body::from(form))
    else {
        return fail("sso_failed");
    };
    let Some(tokens) = fetch_json::<Value>(request).await else {
        return fail("sso_unreachable");
    };
    let email = if pending.issuer == GITHUB { github_email(&tokens).await } else { tokens["id_token"]
        .as_str()
        .and_then(claims)
        .and_then(|c| verified_email(&c, &pending, &settings.client_id)) };
    let Some(email) = email else {
        return fail("sso_failed");
    };
    match work(move || Ok(core.sso_login(&email)?)).await {
        Ok(session) => {
            let mut response = (StatusCode::SEE_OTHER, [(header::LOCATION, "/?signed_in=1")]).into_response();
            let headers = response.headers_mut();
            for cookie in [
                format!(
                    "{COOKIE}={}; Path=/; Secure; HttpOnly; SameSite=Strict",
                    session.bearer()
                ),
                clear_state_cookie(),
            ] {
                if let Ok(value) = cookie.parse() {
                    headers.append(header::SET_COOKIE, value);
                }
            }
            response
        }
        Err(_) => fail("sso_no_account"),
    }
}

async fn settings<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Value>> {
    let session = token(&headers)?;
    let callback = redirect_uri(&headers, CALLBACK_PATH);
    let google_callback = redirect_uri(&headers, GOOGLE_CALLBACK_PATH);
    work(move || {
        let providers: Vec<SsoProviderView> = core.sso_settings(&session)?;
        Ok(Json(json!({ "providers": providers, "redirect_uri": callback, "google_redirect_uri": google_callback })))
    })
    .await
}
async fn add<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: Payload<NewProvider>,
) -> Api<(StatusCode, Json<Value>)> {
    let session = token(&headers)?;
    let auth_core = core.clone();
    let auth_session = token(&headers)?;
    work(move || {
        rmail_core::require(auth_core.is_server_admin(&auth_session)?)?;
        Ok(())
    }).await?;
    let new = payload(data)?;
    let issuer = rmail_core::normalize_issuer(&new.issuer)?;
    // Refuse settings that cannot work: the issuer must publish its OpenID configuration.
    if discover(&issuer).await.is_none() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "sso_discovery_failed"));
    }
    work(move || {
        let id = core.add_sso_provider(
            &session,
            &new.name,
            &issuer,
            &new.client_id,
            &new.client_secret,
        )?;
        Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
    })
    .await
}
async fn reveal_secret<S: Store>(
    State(core): State<MailCore<S>>,
    Path(provider): Path<String>,
    headers: HeaderMap,
) -> Api<Response> {
    let session = token(&headers)?;
    let provider = id(&provider, "invalid_provider_id")?;
    work(move || {
        let secret = core.saved_sso_secret(&session, provider)?;
        Ok(super::secret_response(secret))
    }).await
}

async fn remove<S: Store>(
    State(core): State<MailCore<S>>,
    Path(provider): Path<String>,
    headers: HeaderMap,
) -> Api<StatusCode> {
    let session = token(&headers)?;
    let provider = id(&provider, "invalid_provider_id")?;
    work(move || {
        core.remove_sso_provider(&session, provider)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending() -> Pending {
        Pending {
            provider: 1,
            issuer: "https://id.example.com".into(),
            token_endpoint: "https://id.example.com/token".into(),
            redirect_uri: "https://mail.example.com/api/sso/callback".into(),
            nonce: "n-1".into(),
            verifier: "v".into(),
            started: Instant::now(),
        }
    }
    fn token(claims: Value) -> String {
        format!("e30.{}.sig", URL_SAFE_NO_PAD.encode(claims.to_string()))
    }
    fn later() -> i64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64 + 300
    }

    #[test]
    fn accepts_only_matching_fresh_verified_claims() {
        let good = json!({"iss":"https://id.example.com/","aud":"app","exp":later(),"nonce":"n-1",
            "email":"carol@tweety.email","email_verified":true});
        let read = |v: Value| claims(&token(v)).and_then(|c| verified_email(&c, &pending(), "app"));
        assert_eq!(read(good.clone()).as_deref(), Some("carol@tweety.email"));
        for (key, value) in [
            ("iss", json!("https://evil.example.com")),
            ("aud", json!("other")),
            ("exp", json!(1)),
            ("nonce", json!("n-2")),
            ("email_verified", json!(false)),
        ] {
            let mut bad = good.clone();
            bad[key] = value;
            assert_eq!(read(bad), None, "{key}");
        }
        // A provider that leaves the claim out, or sends something unreadable, is refused.
        for value in [None, Some(json!("yes")), Some(json!(1))] {
            let mut unproven = good.clone();
            match value {
                Some(value) => unproven["email_verified"] = value,
                None => { unproven.as_object_mut().unwrap().remove("email_verified"); }
            }
            assert_eq!(read(unproven), None);
        }
        let mut text = good.clone();
        text["email_verified"] = json!("true");
        assert!(read(text).is_some());
        let mut many = good.clone();
        many["aud"] = json!(["app", "other"]);
        assert_eq!(read(many.clone()), None);
        many["azp"] = json!("app");
        assert!(read(many).is_some());
    }

    #[test]
    fn redirect_uri_comes_from_a_plain_host() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, "bckim-mac.example.ts.net:8443".parse().unwrap());
        assert_eq!(redirect_uri(&headers, GOOGLE_CALLBACK_PATH).as_deref(),
            Some("https://bckim-mac.example.ts.net:8443/auth/google/callback"));
        assert_eq!(
            redirect_uri(&headers, CALLBACK_PATH).as_deref(),
            Some("https://bckim-mac.example.ts.net:8443/api/sso/callback")
        );
        headers.insert(header::HOST, "evil.com/x".parse().unwrap());
        assert_eq!(redirect_uri(&headers, CALLBACK_PATH), None);
    }
}
