use super::{Api, ApiError, Payload, payload, request::id, token, work};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, header},
    response::IntoResponse,
    routing::{get, post},
};
use rmail_core::{DnsPlan, DnsSettings, MailCore, Store};

pub(super) const RELAY_TEST_PATH: &str = "/api/domains/{domain}/relay-test";

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route("/api/dns/nameservers/{name}", get(nameservers::<S>))
        .route("/api/domains/{domain}/dns/domain-connect", post(super::domain_connect::start::<S>))
        .route("/api/domains/{domain}/dns/cloudflare", post(super::cloudflare_dns::connect::<S>))
        .route("/api/system/service-dns", get(service_dns::<S>).put(configure_service_dns::<S>))
        .route(
            "/api/system/public-addresses",
            post(super::public_addresses::detect::<S>),
        )
        .route("/api/domains/{domain}/dns", get(read::<S>).put(save::<S>))
        .route(
            "/api/domains/{domain}/dns/public-addresses",
            post(super::public_addresses::detect_for_domain::<S>),
        )
        .route("/api/domains/{domain}/dns/ownership", post(challenge::<S>))
        .route(
            "/api/domains/{domain}/dns/ownership/verify",
            post(verify_ownership::<S>),
        )
        .route("/api/domains/{domain}/dns/verify", post(verify::<S>))
        .route("/api/domains/{domain}/dns/signing-records", post(prepare_signing::<S>))
        .route("/api/domains/{domain}/dns/mx", post(mx::<S>))
        .route(RELAY_TEST_PATH, post(test_relay::<S>))
        .route("/api/domains/{domain}/dns/spf", post(spf::<S>))
        .route("/api/domains/{domain}/dns/dmarc", post(dmarc::<S>))
        .route("/api/domains/{domain}/dns/reverse", post(reverse::<S>))
        .route(
            "/api/domains/{domain}/dns/zone",
            get(export::<S>).post(export_checked::<S>),
        )
}
async fn nameservers<S: Store>(
    State(core): State<MailCore<S>>, Path(name): Path<String>, headers: HeaderMap,
) -> Api<Json<Vec<String>>> {
    let session = token(&headers)?;
    work(move || Ok(core.admin_roles(&session)?)).await?;
    if name.len() > 253 || !name.contains('.') || !name.split('.').all(|label|
        !label.is_empty() && label.len() <= 63 && !label.starts_with('-') && !label.ends_with('-')
        && label.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')) {
        return Err(ApiError(axum::http::StatusCode::BAD_REQUEST, "invalid_domain"));
    }
    let (_permit, resolver) = verification_resolver().await?;
    Ok(Json(match resolver {
        Some(resolver) => resolver.nameservers(&name).await,
        None => Vec::new(),
    }))
}

async fn prepare_signing<S: Store>(State(core): State<MailCore<S>>, Path(raw): Path<String>, headers: HeaderMap) -> Api<axum::http::StatusCode> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    work(move || {
        core.prepare_signing_records(&session, domain)?;
        Ok(axum::http::StatusCode::NO_CONTENT)
    }).await
}

async fn service_dns<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<Json<Option<rmail_core::ServiceDns>>> {
    let session = token(&headers)?;
    work(move || Ok(Json(core.service_dns(&session)?))).await
}

async fn configure_service_dns<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap, data: Payload<Option<rmail_core::ServiceDns>>) -> Api<axum::http::StatusCode> {
    let session = token(&headers)?;
    let config = payload(data)?;
    work(move || {
        core.configure_service_dns(&session, config)?;
        Ok(axum::http::StatusCode::NO_CONTENT)
    }).await
}

async fn test_relay<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    axum::Extension(clients): axum::Extension<super::ClientListeners>,
) -> Api<axum::http::StatusCode> {
    use axum::http::StatusCode;
    static PROBES: Semaphore = Semaphore::const_new(2);
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let name = work(move || Ok(core.request_relay_test(&session, domain)?)).await?;
    if clients.delivery.for_domain(&name) != rmail_core::DeliveryMode::Relay {
        return Err(ApiError(StatusCode::CONFLICT, "relay_not_configured"));
    }
    let routes = clients.outbound.ok_or(ApiError(
        StatusCode::SERVICE_UNAVAILABLE,
        "relay_not_configured",
    ))?;
    let _permit = PROBES
        .try_acquire()
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "busy"))?;
    routes.test_relay(Some(&name)).await.map_err(|error| {
        tracing::warn!(domain=%name, %error, "Configured SMTP relay test failed");
        if error.kind() == std::io::ErrorKind::TimedOut {
            ApiError(StatusCode::GATEWAY_TIMEOUT, "relay_test_timeout")
        } else {
            ApiError(StatusCode::BAD_GATEWAY, "relay_test_failed")
        }
    })?;
    Ok(StatusCode::NO_CONTENT)
}

async fn challenge<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<rmail_core::OwnershipChallenge>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    work(move || Ok(Json(core.ownership_challenge(&session, domain)?))).await
}

#[derive(serde::Serialize)]
struct OwnershipCheck {
    status: VerificationStatus,
    verified_at: Option<i64>,
}

async fn verify_ownership<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<OwnershipCheck>> {
    let domain = id(&raw, "invalid_domain_id")?;
    let session = token(&headers)?;
    let (session, lease, proof) = {
        let core = core.clone();
        work(move || {
            let (lease, proof) = core.begin_ownership_check(&session, domain)?;
            Ok((session, lease, proof))
        })
        .await?
    };
    let (_permit, resolver) = verification_resolver().await?;
    let status = rmail_dns::check_ownership(resolver, &proof).await;
    let verified_at =
        work(move || Ok(core.finish_ownership_check(Some(&session), lease, status)?)).await?;
    Ok(Json(OwnershipCheck {
        status,
        verified_at,
    }))
}

use super::mail_tls::MailTls;

#[derive(serde::Serialize)]
struct DomainPlan {
    #[serde(flatten)]
    plan: DnsPlan,
    delivery_mode: rmail_core::DeliveryMode,
    mail_tls: Option<MailTls>,
    inbound_smtp: Option<super::client_settings::BoundListener>,
    client_listeners: super::client_settings::ClientServiceStatus,
}
impl DomainPlan {
    fn new(plan: DnsPlan, listeners: &super::ClientListeners) -> Self {
        let mail_tls = plan.settings.as_ref().map(|settings| {
            MailTls::inspect(listeners.mail_certificate.as_ref(), &settings.hostname)
        });
        Self {
            inbound_smtp: listeners.inbound_smtp,
            client_listeners: listeners.client_service_status(),
            delivery_mode: listeners.delivery.for_domain(&plan.domain),
            plan,
            mail_tls,
        }
    }
}
async fn read<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    axum::Extension(listeners): axum::Extension<super::ClientListeners>,
    headers: HeaderMap,
) -> Api<Json<DomainPlan>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    work(move || {
        Ok(Json(DomainPlan::new(
            core.dns_plan(&session, domain)?,
            &listeners,
        )))
    })
    .await
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DnsSettingsInput {
    hostname: String,
    ipv4: Option<String>,
    ipv6: Option<String>,
    #[serde(default)]
    ipv6_confirmed: bool,
}

impl TryFrom<DnsSettingsInput> for DnsSettings {
    type Error = rmail_core::Error;

    fn try_from(input: DnsSettingsInput) -> Result<Self, Self::Error> {
        Ok(Self {
            hostname: input.hostname,
            ipv4: input
                .ipv4
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| Self::Error::InvalidPublicIpv4)?,
            ipv6: input
                .ipv6
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| Self::Error::InvalidPublicIpv6)?,
            ipv6_confirmed: input.ipv6_confirmed,
        })
    }
}

async fn save<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    axum::Extension(listeners): axum::Extension<super::ClientListeners>,
    headers: HeaderMap,
    data: Payload<DnsSettingsInput>,
) -> Api<Json<DomainPlan>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let config = DnsSettings::try_from(payload(data)?)?;
    work(move || {
        Ok(Json(DomainPlan::new(
            core.set_dns_settings(&session, domain, config)?,
            &listeners,
        )))
    })
    .await
}
async fn export<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<impl IntoResponse> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    work(move || {
        Ok((
            [
                (header::CONTENT_TYPE, "text/dns"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=mail.zone",
                ),
            ],
            core.dns_plan(&session, domain)?.zone_file()?,
        ))
    })
    .await
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ExportPolicies {
    shared_spf: Option<String>,
    spf: Option<String>,
    dmarc: Option<String>,
}

fn export_policy(
    expected: &str,
    owner: &str,
    relative: &str,
    inspection: rmail_dns::PolicyInspection,
) -> Api<rmail_core::DnsRecord> {
    if inspection.state == rmail_dns::PolicyState::Unreachable {
        return Err(ApiError(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "zone_lookup_failed",
        ));
    }
    let value = match inspection.state {
        rmail_dns::PolicyState::Missing => inspection.suggestion,
        rmail_dns::PolicyState::Published if inspection.values.len() == 1 =>
            inspection.suggestion.or_else(|| inspection.values.into_iter().next()),
        _ => None,
    };
    let Some(value) = value.filter(|value| inspection.owner == owner && value == expected) else {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "zone_policy_changed",
        ));
    };
    Ok(rmail_core::DnsRecord {
        kind: "TXT",
        fqdn: owner.to_owned(),
        relative_name: Some(relative.to_owned()),
        priority: None,
        value,
    })
}

async fn export_checked<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    axum::Extension(listeners): axum::Extension<super::ClientListeners>,
    headers: HeaderMap,
    data: Payload<ExportPolicies>,
) -> Api<Json<String>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let expected = payload(data)?;
    if expected.spf.is_none() && expected.dmarc.is_none() {
        return Err(rmail_core::Error::Invalid.into());
    }
    let (plan, admin, session) = {
        let core = core.clone();
        work(move || Ok((core.dns_plan(&session, domain)?, core.admin_roles(&session)?.server_admin, session))).await?
    };
    let settings = plan.settings.as_ref().ok_or(rmail_core::Error::Missing)?;
    let addresses: Vec<_> = if allows_direct_spf(&plan, admin) {
        settings.published_addresses().collect()
    } else { Vec::new() };
    let allow_spf_suggestion = listeners.delivery.for_domain(&plan.domain) != rmail_core::DeliveryMode::Relay;
    let (_permit, resolver) = verification_resolver().await?;
    let (spf, dmarc) = tokio::try_join!(
        async {
            let Some(expected) = expected.spf else {
                return Ok(None);
            };
            let inspection = if allow_spf_suggestion {
                let (policy, shared) = inspect_spf(resolver, &plan, &addresses).await;
                if !allows_direct_spf(&plan, admin) && plan.domain != service_domain(&plan) {
                    if shared.state != rmail_dns::PolicyState::Published {
                        return Err(ApiError(axum::http::StatusCode::CONFLICT, "zone_lookup_failed"));
                    }
                    if expected != format!("v=spf1 include:_spf.{} -all", service_domain(&plan)) {
                        return Err(ApiError(axum::http::StatusCode::CONFLICT, "zone_policy_changed"));
                    }
                }
                policy
            } else {
                rmail_dns::check_spf(resolver, &plan.domain, &[]).await
            };
            if inspection.state == rmail_dns::PolicyState::Missing && !allow_spf_suggestion {
                return Err(ApiError(axum::http::StatusCode::CONFLICT, "zone_policy_changed"));
            }
            export_policy(&expected, &format!("{}.", plan.domain), "@", inspection).map(Some)
        },
        async {
            let Some(expected) = expected.dmarc else {
                return Ok(None);
            };
            let inspection = rmail_dns::check_dmarc(resolver, &plan.domain).await;
            export_policy(
                &expected,
                &format!("_dmarc.{}.", plan.domain),
                "_dmarc",
                inspection,
            )
            .map(Some)
        },
    )?;
    let shared = if let Some(value) = expected.shared_spf {
        if !admin || !allow_spf_suggestion || plan.domain != service_domain(&plan) {
            return Err(rmail_core::Error::Denied.into());
        }
        let (_, inspection) = inspect_spf(resolver, &plan, &addresses).await;
        Some(export_policy(&value, &format!("_spf.{}.", plan.domain), "_spf", inspection)?)
    } else { None };
    work(move || {
        let mut current = core.dns_plan(&session, domain)?;
        if current.service_dns != plan.service_dns || current.records != plan.records || current.domain != plan.domain {
            return Err(ApiError(
                axum::http::StatusCode::CONFLICT,
                "zone_policy_changed",
            ));
        }
        current.records.extend(spf);
        current.records.extend(shared);
        current.records.extend(dmarc);
        Ok(Json(current.zone_file()?))
    })
    .await
}

use rmail_dns::{MailDns, VerificationStatus, check_records};
use tokio::sync::Semaphore;

#[derive(serde::Serialize)]
struct CheckedRecord {
    checked_at: i64,
    record: rmail_core::DnsRecord,
    #[serde(flatten)]
    result: rmail_dns::RecordCheck,
}

async fn verify<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Vec<CheckedRecord>>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let (session, plan) = {
        let core = core.clone();
        work(move || {
            let plan = core.dns_plan(&session, domain)?;
            Ok((session, plan))
        })
        .await?
    };
    if plan.settings.is_none() {
        return Err(rmail_core::Error::Missing.into());
    }
    let (_permit, resolver) = verification_resolver().await?;
    let results = check_records(resolver, &plan.records).await;
    work(move || {
        let checked_at =
            core.save_dns_verification(&session, domain, plan.records.clone(), results.clone())?;
        Ok(Json(
            plan.records
                .into_iter()
                .zip(results)
                .map(|(record, result)| CheckedRecord {
                    checked_at,
                    record,
                    result,
                })
                .collect(),
        ))
    })
    .await
}

pub(super) async fn verification_resolver() -> Api<(
    tokio::sync::SemaphorePermit<'static>,
    Option<&'static MailDns>,
)> {
    static CHECKS: Semaphore = Semaphore::const_new(4);
    // Opening the DNS page and immediately generating records can overlap two sets of checks.
    let busy = || ApiError(axum::http::StatusCode::SERVICE_UNAVAILABLE, "busy");
    let permit = tokio::time::timeout(std::time::Duration::from_secs(10), CHECKS.acquire())
        .await
        .map_err(|_| busy())?
        .map_err(|_| busy())?;
    let resolver = rmail_dns::verification_resolver().await;
    Ok((permit, resolver))
}

async fn reverse<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Vec<rmail_dns::ReverseCheck>>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let plan = work(move || Ok(core.dns_plan(&session, domain)?)).await?;
    let settings = plan.settings.ok_or(rmail_core::Error::Missing)?;
    let (_permit, resolver) = verification_resolver().await?;
    let checked = rmail_dns::check_reverse(resolver, &settings).await;
    Ok(Json(checked))
}

async fn mx<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<rmail_dns::PublishedMx>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let name = work(move || Ok(core.dns_plan(&session, domain)?.domain)).await?;
    let (_permit, resolver) = verification_resolver().await?;
    Ok(Json(rmail_dns::inspect_mx(resolver, &name).await))
}

async fn dmarc<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<rmail_dns::DmarcInspection>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let name = work(move || Ok(core.dns_plan(&session, domain)?.domain)).await?;
    let (_permit, resolver) = verification_resolver().await?;
    Ok(Json(rmail_dns::check_dmarc(resolver, &name).await))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SpfRequest {
    direct_senders: Vec<std::net::IpAddr>,
}

fn checked_direct_senders(
    settings: &DnsSettings,
    requested: &[std::net::IpAddr],
) -> rmail_core::Result<Vec<std::net::IpAddr>> {
    let published: Vec<_> = settings.published_addresses().collect();
    if published.len() != requested.len() || !published.iter().all(|ip| requested.contains(ip)) {
        return Err(rmail_core::Error::Invalid);
    }
    Ok(published)
}

fn hosted_spf_suggestion(policy: &rmail_dns::PolicyInspection, host: &str) -> Option<String> {
    let expected = format!("v=spf1 include:{host} -all");
    match (policy.state, policy.values.as_slice()) {
        (rmail_dns::PolicyState::Missing, _) => Some(expected),
        (rmail_dns::PolicyState::Published, [current]) if current != &expected => Some(expected),
        _ => None,
    }
}

fn service_domain(plan: &DnsPlan) -> &str {
    plan.service_dns.as_ref().map_or("crayon.email", |config| config.domain.as_str())
}

// Hosted subscribers inherit the shared SPF. Their inbound MX addresses are not
// evidence of which IPs send outbound mail, even when shared DNS is unavailable.
fn allows_direct_spf(plan: &DnsPlan, admin: bool) -> bool {
    admin && (plan.service_dns.is_none() || plan.domain == service_domain(plan))
}

fn ip_only_policy(value: &str) -> bool {
    let mut terms = value.split_ascii_whitespace();
    if terms.next() != Some("v=spf1") || terms.next_back() != Some("-all") || terms.clone().next().is_none() { return false; }
    terms.all(|term| term.strip_prefix("ip4:").is_some_and(|ip| ip.parse::<std::net::Ipv4Addr>().is_ok())
        || term.strip_prefix("ip6:").is_some_and(|ip| ip.parse::<std::net::Ipv6Addr>().is_ok()))
}

async fn inspect_spf(resolver: Option<&MailDns>, plan: &DnsPlan, addresses: &[std::net::IpAddr]) -> (rmail_dns::PolicyInspection, rmail_dns::PolicyInspection) {
    let service = service_domain(plan);
    let host = format!("_spf.{service}");
    let (mut result, mut shared) = tokio::join!(
        rmail_dns::check_spf(resolver, &plan.domain, addresses),
        rmail_dns::check_spf(resolver, &host, &[]),
    );
    if plan.domain == service {
        if shared.state == rmail_dns::PolicyState::Missing {
            let source = match (result.state, result.values.as_slice()) {
                (rmail_dns::PolicyState::Published, [record]) => Some(record.as_str()),
                (rmail_dns::PolicyState::Missing, _) => result.suggestion.as_deref(),
                _ => None,
            };
            let own_include = format!("include:{host}");
            shared.suggestion = source.map(|record| record.split_ascii_whitespace()
                .filter(|term| !term.eq_ignore_ascii_case(&own_include)).collect::<Vec<_>>().join(" "))
                .filter(|value| ip_only_policy(value));
        }
    } else if shared.state == rmail_dns::PolicyState::Published && plan.domain != host {
        result.suggestion = hosted_spf_suggestion(&result, &host);
    }
    (result, shared)
}

#[derive(serde::Serialize)]
struct SpfResponse {
    #[serde(flatten)]
    policy: rmail_dns::PolicyInspection,
    #[serde(skip_serializing_if = "Option::is_none")]
    shared: Option<rmail_dns::PolicyInspection>,
}

async fn spf<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    axum::Extension(listeners): axum::Extension<super::ClientListeners>,
    data: Payload<SpfRequest>,
) -> Api<Json<SpfResponse>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let requested = payload(data)?.direct_senders;
    let (plan, admin) = work(move || Ok((core.dns_plan(&session, domain)?, core.admin_roles(&session)?.server_admin))).await?;
    let senders = if requested.is_empty() {
        requested
    } else {
        if !allows_direct_spf(&plan, admin) {
            return Err(rmail_core::Error::Invalid.into());
        }
        let settings = plan.settings.as_ref().ok_or(rmail_core::Error::Invalid)?;
        if listeners.delivery.for_domain(&plan.domain) == rmail_core::DeliveryMode::Relay {
            return Err(rmail_core::Error::Invalid.into());
        }
        checked_direct_senders(settings, &requested)?
    };
    let (_permit, resolver) = verification_resolver().await?;
    let inspection = if listeners.delivery.for_domain(&plan.domain) == rmail_core::DeliveryMode::Relay {
        SpfResponse { policy: rmail_dns::check_spf(resolver, &plan.domain, &[]).await, shared: None }
    } else {
        let (policy, shared) = inspect_spf(resolver, &plan, &senders).await;
        SpfResponse { policy, shared: (admin && plan.domain == service_domain(&plan)).then_some(shared) }
    };
    Ok(Json(inspection))
}

#[cfg(test)]
mod export_tests {
    use super::*;
    use rmail_dns::PolicyState;

    fn check(state: PolicyState, owner: &str, value: Option<&str>) -> rmail_dns::PolicyInspection {
        rmail_dns::PolicyInspection {
            state,
            owner: owner.into(),
            values: Vec::new(),
            suggestion: value.map(str::to_owned),
        }
    }

    #[test]
    fn hosted_domains_export_one_service_policy_regardless_of_previous_senders() {
        let host = "_spf.crayon.email";
        let expected = "v=spf1 include:_spf.crayon.email -all";
        let missing = check(PolicyState::Missing, "latchy.app.", None);
        assert_eq!(hosted_spf_suggestion(&missing, host).as_deref(), Some(expected));
        let mut old = check(PolicyState::Published, "reclips.app.", None);
        old.values.push("v=spf1 ip4:115.68.220.120 include:_spf.mx.cloudflare.net include:_spf.crayon.email ~all".into());
        old.suggestion = hosted_spf_suggestion(&old, host);
        let exported = export_policy(expected, "reclips.app.", "@", old).ok().unwrap();
        assert_eq!(exported.value, expected);
        let mut current = check(PolicyState::Published, "reclips.app.", None);
        current.values.push(expected.into());
        assert!(hosted_spf_suggestion(&current, host).is_none());
    }

    #[test]
    fn dual_stack_sender_confirmation_uses_zone_export_order() {
        let settings = DnsSettings {
            hostname: "mx.example.net".into(),
            ipv4: Some("8.8.8.8".parse().unwrap()),
            ipv6: Some("2606:4700:4700::1111".parse().unwrap()),
            ipv6_confirmed: true,
        };
        let expected: Vec<_> = settings.published_addresses().collect();
        let [v4, v6] = expected[..] else {
            panic!("expected dual stack")
        };
        assert_eq!(
            checked_direct_senders(&settings, &[v6, v4]).unwrap(),
            expected
        );
        for invalid in [vec![v4], vec![v6, v6], vec![v6, "1.1.1.1".parse().unwrap()]] {
            assert!(checked_direct_senders(&settings, &invalid).is_err());
        }
    }

    #[test]
    fn checked_export_serializes_missing_policies_in_the_domain_zone() {
        let mut plan = DnsPlan {
            service_dns: None,
            active: true,
            domain: "example.test".into(),
            settings: Some(DnsSettings {
                hostname: "mail.example.test".into(),
                ipv4: None,
                ipv6: None,
                ipv6_confirmed: false,
            }),
            ttl_seconds: 3600,
            records: Vec::new(),
            ownership: None,
            forwarding_ownership: None,
            verification: None,
        };
        for (relative, owner, expected) in [
            ("@", "example.test.", "v=spf1 ip4:8.8.8.8 -all"),
            ("_dmarc", "_dmarc.example.test.", "v=DMARC1; p=none"),
        ] {
            let inspected = check(PolicyState::Missing, owner, Some(expected));
            plan.records.push(
                export_policy(expected, owner, relative, inspected)
                    .ok()
                    .unwrap(),
            );
        }
        assert_eq!(
            plan.zone_file().unwrap(),
            "$ORIGIN example.test.\n$TTL 3600\n; SPF: authorized senders. Update the existing SPF TXT if present.\n@ IN TXT \"v=spf1 ip4:8.8.8.8 -all\"\n; DMARC: policy for messages that fail sender authentication\n_dmarc IN TXT \"v=DMARC1; p=none\"\n"
        );
    }

    #[test]
    fn changed_inherited_or_unreachable_policies_cannot_be_exported() {
        let owner = "_dmarc.example.test.";
        let expected = "v=DMARC1; p=none";
        let conflict = |result| {
            matches!(
                export_policy(expected, owner, "_dmarc", result),
                Err(ApiError(
                    axum::http::StatusCode::CONFLICT,
                    "zone_policy_changed"
                ))
            )
        };
        let mut published = check(PolicyState::Published, owner, None);
        published.values.push(expected.to_owned());
        assert!(export_policy(expected, owner, "_dmarc", published).is_ok());
        for state in [
            PolicyState::Parent,
            PolicyState::Published,
            PolicyState::Review,
            PolicyState::Duplicate,
        ] {
            assert!(conflict(check(state, owner, Some(expected))));
        }
        assert!(conflict(check(
            PolicyState::Missing,
            "_dmarc.test.",
            Some(expected)
        )));
        assert!(conflict(check(
            PolicyState::Missing,
            owner,
            Some("different")
        )));
        assert!(conflict(check(PolicyState::Missing, owner, None)));
        assert!(matches!(
            export_policy(
                expected,
                owner,
                "_dmarc",
                check(PolicyState::Unreachable, owner, None)
            ),
            Err(ApiError(
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "zone_lookup_failed"
            ))
        ));
    }
}
