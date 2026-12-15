//! Signed Cloudflare synchronous setup for the shared Crayon Email service.
use super::{Api, ApiError, request::id, token, work};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::Url;
use ring::{
    rand::SystemRandom,
    signature::{RSA_PKCS1_SHA256, RsaKeyPair},
};
use rmail_core::{MailCore, Store};

const APPLY: &str = "https://dash.cloudflare.com/domainconnect/v2/domainTemplates/providers/crayon.email/services/mail/apply";

fn unavailable() -> ApiError {
    ApiError(StatusCode::SERVICE_UNAVAILABLE, "dcUnavailable")
}

pub(super) async fn start<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Option<String>>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let (plan, proof) = work(move || {
        let plan = core.dns_plan(&session, domain)?;
        let proof = core.ownership_challenge(&session, domain)?;
        Ok((plan, proof.record))
    })
    .await?;
    let Some(path) = std::env::var_os("CRAYON_DOMAIN_CONNECT_KEY_FILE") else {
        return Ok(Json(None));
    };
    if !plan
        .records
        .iter()
        .any(|r| r.kind == "MX" && r.value.trim_end_matches('.') == "mail.crayon.email")
        || plan
            .service_dns
            .as_ref()
            .is_some_and(|s| s.domain != "crayon.email")
    {
        return Ok(Json(None));
    }
    let dkim = plan
        .records
        .iter()
        .find(|r| r.kind == "TXT" && r.value.starts_with("v=DKIM1"))
        .ok_or_else(unavailable)?;
    let selector = dkim
        .relative_name
        .as_deref()
        .and_then(|name| name.strip_suffix("._domainkey"))
        .ok_or_else(unavailable)?;
    let public_key = dkim
        .value
        .strip_prefix("v=DKIM1; k=ed25519; p=")
        .ok_or_else(unavailable)?;
    let ownership_token = proof
        .value
        .strip_prefix("rmail-verification=")
        .ok_or_else(unavailable)?;
    let key = tokio::fs::read(path).await.map_err(|_| unavailable())?;
    let key = RsaKeyPair::from_pkcs8(&key).map_err(|_| unavailable())?;
    let (_permit, resolver) = super::dns::verification_resolver().await?;
    let policy = rmail_dns::check_dmarc(resolver, &plan.domain).await;
    let groups = if policy.state == rmail_dns::PolicyState::Missing {
        "mail,dmarc"
    } else {
        "mail"
    };
    let mut url = Url::parse(APPLY).expect("static Cloudflare URL");
    url.query_pairs_mut().extend_pairs([
        ("domain", plan.domain.as_str()),
        ("selector", selector),
        ("dkim", public_key),
        ("proof", ownership_token),
        ("groupId", groups),
        ("redirect_uri", "https://crayon.email/"),
    ]);
    let query = url.query().unwrap_or_default().replace('+', "%20");
    let mut signature = vec![0; key.public().modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        query.as_bytes(),
        &mut signature,
    )
    .map_err(|_| unavailable())?;
    url.set_query(Some(&query));
    url.query_pairs_mut()
        .append_pair("key", "dc1")
        .append_pair("sig", &STANDARD.encode(signature));
    Ok(Json(Some(url.to_string())))
}
