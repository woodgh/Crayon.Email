//! A DNS claim proves control before a tenant can reserve a name. Only the
//! digest is published. Knowing the public TXT value cannot redeem the claim.
use super::{Api, ApiError, dns::verification_resolver};
use axum::http::StatusCode;
use rmail_core::{DnsRecord, OwnershipChallenge};
use sha2::{Digest, Sha256};

pub(super) fn challenge(domain: &str, secret: Option<&str>) -> Api<OwnershipChallenge> {
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if domain.len() + "_crayon-claim.".len() > 253 || !domain.contains('.') || !rmail_core::valid_hostname(&domain) {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid_domain"));
    }
    let secret = secret
        .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or(ApiError(StatusCode::FORBIDDEN, "domainClaimRequired"))?;
    let digest = Sha256::digest(format!("crayon-claim-v1:{domain}:{secret}").as_bytes());
    Ok(OwnershipChallenge {
        record: DnsRecord {
            kind: "TXT",
            fqdn: format!("_crayon-claim.{domain}."),
            relative_name: Some("_crayon-claim".into()),
            value: format!("crayon-claim={digest:x}"),
            priority: None,
        },
        verified_at: None,
    })
}

pub(super) async fn verify(domain: &str, secret: Option<&str>) -> Api<()> {
    let proof = challenge(domain, secret)?;
    let (_permit, resolver) = verification_resolver().await?;
    match rmail_dns::check_ownership(resolver, &proof).await {
        rmail_dns::VerificationStatus::Verified => Ok(()),
        _ => Err(ApiError(StatusCode::FORBIDDEN, "domainClaimRequired")),
    }
}

/// Whether the caller already proved the name: operators always have, tenants only with a
/// published claim. Registering without proof is allowed and leaves the domain pending.
pub(super) async fn proven<S: rmail_core::Store>(
    core: &rmail_core::MailCore<S>,
    headers: &axum::http::HeaderMap,
    domain: &str,
    secret: Option<&str>,
) -> Api<bool> {
    let core = core.clone();
    let token = super::token(headers)?;
    if super::work(move || Ok(core.is_server_admin(&token)?)).await? {
        return Ok(true);
    }
    match secret.filter(|secret| !secret.is_empty()) {
        Some(secret) => Ok(verify(domain, Some(secret)).await.is_ok()),
        None => Ok(false),
    }
}

/// Operators provision infrastructure directly; tenants prove the new name on each claim.
pub(super) async fn verify_tenant<S: rmail_core::Store>(
    core: &rmail_core::MailCore<S>,
    headers: &axum::http::HeaderMap,
    domain: &str,
    secret: Option<&str>,
) -> Api<()> {
    let core = core.clone();
    let token = super::token(headers)?;
    if super::work(move || Ok(core.is_server_admin(&token)?)).await? {
        return Ok(());
    }
    verify(domain, secret).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claim_matches_browser_format_and_is_bound_to_domain_and_secret() {
        let secret = "ab".repeat(32);
        let record = challenge("Tenant.Example.", Some(&secret))
            .ok()
            .unwrap()
            .record;
        assert_eq!(record.fqdn, "_crayon-claim.tenant.example.");
        assert_eq!(
            record.value,
            "crayon-claim=560a3529d04fb7e65ca92c43b9f8d3e4fdb3f4c8aae549201aaacc85b36fff7d"
        );
        assert_ne!(
            challenge("other.example", Some(&secret))
                .ok()
                .unwrap()
                .record
                .value,
            record.value
        );
        assert_ne!(
            challenge("tenant.example", Some(&"cd".repeat(32)))
                .ok()
                .unwrap()
                .record
                .value,
            record.value
        );
        assert!(challenge("tenant.example", None).is_err());
        assert!(challenge("tenant.example", Some(&record.value)).is_err());
    }
}
