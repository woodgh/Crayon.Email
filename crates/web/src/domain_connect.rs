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
/// Cloudflare's public Domain Connect query: 200 once it has enabled the template.
const TEMPLATE: &str = "https://api.cloudflare.com/client/v4/dns/domainconnect/v2/domainTemplates/providers/crayon.email/services/mail";

/// Whether Cloudflare applies the template, as last checked.
#[derive(Clone, Copy, serde::Serialize)]
pub(super) struct Support {
    active: bool,
    /// Unix seconds of the last answer from Cloudflare; absent until one arrives.
    checked_at: Option<i64>,
}

/// Last result and when to ask again. Customers opening the connect screen reuse it.
static SUPPORT: std::sync::Mutex<Option<(std::time::Instant, Support)>> =
    std::sync::Mutex::new(None);

/// How long to trust an answer. A failed query keeps the previous answer briefly.
fn next_check(
    answer: Option<bool>,
    previous: Option<Support>,
    now: i64,
) -> (Support, std::time::Duration) {
    use std::time::Duration;
    match answer {
        Some(true) => (
            Support {
                active: true,
                checked_at: Some(now),
            },
            Duration::from_secs(6 * 3600),
        ),
        Some(false) => (
            Support {
                active: false,
                checked_at: Some(now),
            },
            Duration::from_secs(3600),
        ),
        None => (
            previous.unwrap_or(Support {
                active: false,
                checked_at: None,
            }),
            Duration::from_secs(600),
        ),
    }
}

async fn query_template() -> Option<bool> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .ok()?;
    match client.get(TEMPLATE).send().await.ok()?.status() {
        reqwest::StatusCode::OK => Some(true),
        reqwest::StatusCode::NOT_FOUND => Some(false),
        _ => None,
    }
}

pub(super) async fn template_support() -> Support {
    let cached = *SUPPORT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((until, support)) = cached
        && std::time::Instant::now() < until
    {
        return support;
    }
    let answer = query_template().await;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let (support, ttl) = next_check(answer, cached.map(|(_, s)| s), now);
    *SUPPORT.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((std::time::Instant::now() + ttl, support));
    support
}

#[derive(serde::Serialize)]
pub(super) struct Status {
    key_configured: bool,
    #[serde(flatten)]
    support: Support,
}

/// Server administrators see whether one-click approval is live without waiting for mail.
pub(super) async fn status<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Status>> {
    let session = token(&headers)?;
    work(move || Ok(rmail_core::require(core.is_server_admin(&session)?)?)).await?;
    Ok(Json(Status {
        key_configured: std::env::var_os("CRAYON_DOMAIN_CONNECT_KEY_FILE").is_some(),
        support: template_support().await,
    }))
}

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
    // Until Cloudflare enables the template, approval would fail there: offer manual setup.
    if !template_support().await.active {
        return Ok(Json(None));
    }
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
    let (selector, public_key) = dkim_key(&plan.records, "ed25519").ok_or_else(unavailable)?;
    let (rsa_selector, rsa_public_key) = dkim_key(&plan.records, "rsa").ok_or_else(unavailable)?;
    // The template publishes the proof under the new label; older challenges stay on manual setup.
    let ownership_token = proof
        .value
        .strip_prefix(rmail_core::OWNERSHIP_PREFIX)
        .ok_or_else(unavailable)?;
    let key = tokio::fs::read(path).await.map_err(|_| unavailable())?;
    let key = RsaKeyPair::from_pkcs8(&key).map_err(|_| unavailable())?;
    let (_permit, resolver) = super::dns::verification_resolver().await?;
    let policy = rmail_dns::check_dmarc(resolver, &plan.domain).await;
    // One approval sets up receiving and sending; DMARC only when the domain has no policy yet.
    let groups = if policy.state == rmail_dns::PolicyState::Missing {
        "receive,send,dmarc"
    } else {
        "receive,send"
    };
    // Back to the domain's connect screen, which then checks the new records.
    let redirect = format!("https://crayon.email/?connected={domain}");
    let mut url = Url::parse(APPLY).expect("static Cloudflare URL");
    url.query_pairs_mut().extend_pairs([
        ("domain", plan.domain.as_str()),
        ("selector", selector),
        ("dkim", public_key),
        ("rsaselector", rsa_selector),
        ("rsadkim", rsa_public_key),
        ("proof", ownership_token),
        ("groupId", groups),
        ("redirect_uri", redirect.as_str()),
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

/// Selector and base64 key of the domain's DKIM record of one key type.
fn dkim_key<'a>(records: &'a [rmail_core::DnsRecord], kind: &str) -> Option<(&'a str, &'a str)> {
    let prefix = format!("v=DKIM1; k={kind}; p=");
    records.iter().find_map(|record| {
        let key = record.value.strip_prefix(&prefix)?;
        let selector = record
            .relative_name
            .as_deref()?
            .strip_suffix("._domainkey")?;
        Some((selector, key))
    })
}

#[cfg(test)]
mod tests {
    use super::{Support, dkim_key, next_check};
    use std::time::Duration;

    #[test]
    fn keeps_the_last_answer_briefly_when_cloudflare_cannot_be_reached() {
        let (support, ttl) = next_check(Some(true), None, 10);
        assert!(
            support.active && support.checked_at == Some(10) && ttl == Duration::from_secs(21600)
        );
        let (support, ttl) = next_check(Some(false), Some(support), 20);
        assert!(
            !support.active && support.checked_at == Some(20) && ttl == Duration::from_secs(3600)
        );
        let live = Support {
            active: true,
            checked_at: Some(30),
        };
        let (support, ttl) = next_check(None, Some(live), 40);
        assert!(
            support.active && support.checked_at == Some(30) && ttl == Duration::from_secs(600)
        );
        let (support, _) = next_check(None, None, 50);
        assert!(!support.active && support.checked_at.is_none());
    }
    use rmail_core::DnsRecord;

    fn txt(relative: &str, value: &str) -> DnsRecord {
        DnsRecord {
            kind: "TXT",
            fqdn: format!("{relative}.example.com."),
            relative_name: Some(relative.into()),
            value: value.into(),
            priority: None,
        }
    }

    #[test]
    fn finds_each_dkim_key_by_type() {
        let records = [
            txt("rs0011._domainkey", "v=DKIM1; k=rsa; p=RSAKEY"),
            txt("rm0022._domainkey", "v=DKIM1; k=ed25519; p=EDKEY"),
        ];
        assert_eq!(dkim_key(&records, "rsa"), Some(("rs0011", "RSAKEY")));
        assert_eq!(dkim_key(&records, "ed25519"), Some(("rm0022", "EDKEY")));
        assert_eq!(dkim_key(&records[..1], "ed25519"), None);
    }
}
