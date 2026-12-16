//! Signed Cloudflare synchronous setup for the shared Crayon Email service.
use super::{Api, ApiError, request::id, token, work};
use axum::{
    Json,
    extract::{Path, Query, State},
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

#[derive(Clone, Copy, Default, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Stage {
    #[default]
    Receive,
    Send,
}

#[derive(serde::Deserialize)]
pub(super) struct Options {
    #[serde(default)]
    stage: Stage,
}

pub(super) async fn start<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    Query(options): Query<Options>,
    headers: HeaderMap,
) -> Api<Json<Option<String>>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let path = std::env::var_os("CRAYON_DOMAIN_CONNECT_KEY_FILE");
    let prepare = path.is_some() && matches!(options.stage, Stage::Send);
    let (plan, proof) = work(move || {
        let plan = if prepare {
            core.prepare_signing_records(&session, domain)?
        } else {
            core.dns_plan(&session, domain)?
        };
        let proof = core.ownership_challenge(&session, domain)?;
        Ok((plan, proof.record))
    })
    .await?;
    let Some(path) = path else {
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
    let ownership_token = proof
        .value
        .strip_prefix("crayon-verification=")
        .or_else(|| proof.value.strip_prefix("rmail-verification="))
        .ok_or_else(unavailable)?;
    let key = tokio::fs::read(path).await.map_err(|_| unavailable())?;
    let key = RsaKeyPair::from_pkcs8(&key).map_err(|_| unavailable())?;
    let (stage, groups) = match options.stage {
        Stage::Receive => ("receive", "receive"),
        Stage::Send => {
            let (_permit, resolver) = super::dns::verification_resolver().await?;
            let policy = rmail_dns::check_dmarc(resolver, &plan.domain).await;
            let groups = if policy.state == rmail_dns::PolicyState::Missing {
                "send,dmarc"
            } else {
                "send"
            };
            ("send", groups)
        }
    };
    let redirect = format!("https://crayon.email/?connect_domain={domain}&stage={stage}");
    let mut url = Url::parse(APPLY).expect("static Cloudflare URL");
    url.query_pairs_mut().extend_pairs([
        ("domain", plan.domain.as_str()),
        ("proof", ownership_token),
        ("groupId", groups),
        ("redirect_uri", redirect.as_str()),
    ]);
    if matches!(options.stage, Stage::Send) {
        for (prefix, selector_param, key_param) in [
            ("v=DKIM1; k=ed25519; p=", "selector", "dkim"),
            ("v=DKIM1; k=rsa; p=", "rsaselector", "rsadkim"),
        ] {
            let (selector, key) = plan
                .records
                .iter()
                .find_map(|row| {
                    Some((
                        row.relative_name.as_deref()?.strip_suffix("._domainkey")?,
                        row.value.strip_prefix(prefix)?,
                    ))
                })
                .ok_or_else(unavailable)?;
            url.query_pairs_mut()
                .append_pair(selector_param, selector)
                .append_pair(key_param, key);
        }
    }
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
