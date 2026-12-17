use super::request::{Pagination, id, page};
use super::{Api, Payload, payload, token, work};
use axum::{
    Json, Router,
    extract::{ConnectInfo, Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, patch, put},
};
use rmail_core::{AccountSummary, DirectoryPage, DomainSummary, MailCore, QuotaTarget, Store};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route(
            "/api/domain-favicon/{name}",
            get(super::favicon::preview::<S>),
        )
        .route(
            "/api/domains/{domain}/favicon",
            get(super::favicon::saved::<S>).post(super::favicon::refresh::<S>),
        )
        .route(
            "/api/admin/mailbox/{folder}/{uid}/preview",
            get(admin_preview::<S>),
        )
        .route(
            "/api/admin/mailbox/{folder}/{uid}/reply-target",
            get(admin_reply_target::<S>),
        )
        .route(
            "/api/admin/mailbox/{folder}/{uid}/remove",
            axum::routing::post(admin_remove::<S>),
        )
        .route(
            "/api/admin/mailbox/compose",
            axum::routing::post(admin_send::<S>),
        )
        .route(
            "/api/admin/mailbox/{folder}/{uid}/restore",
            axum::routing::post(admin_restore::<S>),
        )
        .route(
            "/api/admin/mailbox/{folder}/{uid}/classification",
            axum::routing::post(admin_classify::<S>),
        )
        .route("/api/admin/mailbox", get(admin_mailbox::<S>))
        .route("/api/domain-requests", get(requests::<S>))
        .route("/api/domain-requests/{name}/verify", axum::routing::post(verify_request::<S>))
        .route("/api/domains", get(domains::<S>).post(domain::<S>))
        .route(
            "/api/domains/{domain}/forwarding-usage",
            get(monthly_forwarding::<S>),
        )
        .route("/api/domains/{domain}/traffic", get(domain_traffic::<S>))
        .route(
            "/api/domains/{domain}",
            patch(domain_state::<S>).put(edit_domain::<S>).delete(delete_domain::<S>),
        )
        .route(
            "/api/domains/{domain}/accounts",
            get(accounts::<S>).post(account::<S>),
        )
        .route(
            "/api/domains/{domain}/administrators",
            get(administrators::<S>).post(grant_by_address::<S>),
        )
        .route(
            "/api/domains/{domain}/quota",
            get(read_domain_quota::<S>).put(domain_quota::<S>),
        )
        .route(
            "/api/accounts/{account}/quota",
            get(read_account_quota::<S>).put(account_quota::<S>),
        )
        .route(
            "/api/accounts/{account}/deletion-preview",
            get(account_deletion_preview::<S>),
        )
        .route(
            "/api/accounts/{account}",
            patch(account_state::<S>).delete(delete_account::<S>),
        )
        .route(
            "/api/accounts/{account}/password",
            put(reset_account_password::<S>),
        )
        .route(
            "/api/domains/{domain}/administrators/{account}",
            put(grant::<S>).delete(revoke::<S>),
        )
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ComposeMail {
    account: rmail_core::Id,
    to: String,
    #[serde(default)]
    cc: String,
    #[serde(default)]
    bcc: String,
    subject: String,
    markdown: String,
    html: Option<String>,
}
async fn admin_send<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: Payload<ComposeMail>,
) -> Api<StatusCode> {
    let admin = token(&headers)?;
    let mail = payload(data)?;
    work(move || {
        core.admin_send_document(
            &admin,
            mail.account,
            rmail_core::DraftContent {
                to: mail.to, cc: mail.cc, bcc: mail.bcc,
                subject: mail.subject, markdown: mail.markdown, ..Default::default()
            },
            mail.html,
        )?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn admin_reply_target<S: Store>(
    State(core): State<MailCore<S>>,
    Path((folder, uid)): Path<(rmail_core::Id, u32)>,
    headers: HeaderMap,
) -> Api<Json<Value>> {
    let admin = token(&headers)?;
    work(move || {
        let (to, subject) = core.admin_reply_target(&admin, folder, uid)?;
        Ok(Json(json!({"to":to,"subject":subject})))
    })
    .await
}
#[derive(Deserialize)]
struct RemoveMail {
    permanent: bool,
}
async fn admin_remove<S: Store>(
    State(core): State<MailCore<S>>,
    Path((folder, uid)): Path<(rmail_core::Id, u32)>,
    headers: HeaderMap,
    data: Payload<RemoveMail>,
) -> Api<StatusCode> {
    let admin = token(&headers)?;
    let request = payload(data)?;
    work(move || {
        core.admin_remove_message(&admin, folder, uid, request.permanent)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn admin_restore<S: Store>(
    State(core): State<MailCore<S>>,
    Path((folder, uid)): Path<(rmail_core::Id, u32)>,
    headers: HeaderMap,
) -> Api<StatusCode> {
    let admin = token(&headers)?;
    work(move || {
        core.admin_restore_message(&admin, folder, uid)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn admin_classify<S: Store>(
    State(core): State<MailCore<S>>,
    Path((folder, uid)): Path<(rmail_core::Id, u32)>,
    headers: HeaderMap,
    data: Payload<super::mailbox::Classification>,
) -> Api<StatusCode> {
    let admin = token(&headers)?;
    let request = payload(data)?;
    work(move || {
        if let Some(rule) = request.rule {
            if !request.spam { return Err(super::ApiError(StatusCode::BAD_REQUEST, "invalid_input")); }
            core.apply_message_spam_rule(&admin, folder, uid, true, matches!(rule, super::mailbox::SpamField::Subject))?;
        } else {
            core.admin_classify_message(&admin, folder, uid, request.spam)?;
        }
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn admin_preview<S: Store>(
    State(core): State<MailCore<S>>,
    Path((folder, uid)): Path<(rmail_core::Id, u32)>,
    headers: HeaderMap,
) -> Api<Json<rmail_core::MessagePreview>> {
    let admin = token(&headers)?;
    work(move || Ok(Json(core.admin_message_preview(&admin, folder, uid)?))).await
}

#[derive(Deserialize)]
struct MailFilter {
    domain: Option<rmail_core::Id>,
    folder: String,
    #[serde(default)]
    offset: u32,
}
async fn admin_mailbox<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    query: Result<axum::extract::Query<MailFilter>, axum::extract::rejection::QueryRejection>,
) -> Api<Json<Value>> {
    let auth = token(&headers)?;
    let filter = page(query)?;
    work(move || {
        let mut items =
            core.admin_mail_entries(&auth, filter.domain, filter.folder, filter.offset)?;
        let page_size = rmail_core::AdminMailEntry::PAGE_SIZE;
        let more = items.len() > page_size;
        items.truncate(page_size);
        Ok(Json(
            json!({"items":items,"more":more,"page_size":page_size}),
        ))
    })
    .await
}
async fn domains<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    q: Pagination,
) -> Api<Json<DirectoryPage<DomainSummary>>> {
    let auth = token(&headers)?;
    let page = page(q)?;
    work(move || Ok(Json(core.managed_domains(&auth, page.after, page.limit)?))).await
}
async fn monthly_forwarding<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Vec<rmail_core::MonthlyForwarding>>> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    work(move || Ok(Json(core.monthly_forwarding(&auth, domain)?))).await
}
#[derive(Deserialize)]
struct TrafficWindow {
    days: Option<u16>,
}

async fn domain_traffic<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    axum::extract::Query(window): axum::extract::Query<TrafficWindow>,
    headers: HeaderMap,
) -> Api<Json<Vec<rmail_core::DailyTraffic>>> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    work(move || Ok(Json(core.domain_traffic_days(&auth, domain, window.days.unwrap_or(7))?))).await
}
async fn accounts<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    q: Pagination,
) -> Api<Json<DirectoryPage<AccountSummary>>> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let page = page(q)?;
    work(move || {
        Ok(Json(
            core.domain_accounts(&auth, domain, page.after, page.limit)?,
        ))
    })
    .await
}
async fn read_domain_quota<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Value>> {
    read_quota(
        core,
        headers,
        QuotaTarget::Domain(id(&raw, "invalid_domain_id")?),
    )
    .await
}
async fn read_account_quota<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Value>> {
    read_quota(
        core,
        headers,
        QuotaTarget::Account(id(&raw, "invalid_account_id")?),
    )
    .await
}
async fn read_quota<S: Store>(
    core: MailCore<S>,
    headers: HeaderMap,
    target: QuotaTarget,
) -> Api<Json<Value>> {
    let session = token(&headers)?;
    work(move||{
        let usage=core.quota_usage(&session,target)?;
        Ok(Json(json!({"quota":usage.quota.to_string(),"used":usage.used.to_string(),"daily_limit":usage.daily_limit.to_string(),"sent_today":usage.sent_today.to_string()})))
    }).await
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Limit {
    Integer(i64),
    Decimal(String),
}
impl Limit {
    fn value(self) -> Result<i64, rmail_core::Error> {
        match self {
            Self::Integer(v) => Ok(v),
            Self::Decimal(s) if s.bytes().all(|c| c.is_ascii_digit()) => {
                s.parse().map_err(|_| rmail_core::Error::Invalid)
            }
            _ => Err(rmail_core::Error::Invalid),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Quota {
    quota: Option<Limit>,
    daily_limit: Option<Limit>,
}
async fn domain_quota<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<Quota>,
) -> Api<StatusCode> {
    set_quota(
        core,
        headers,
        QuotaTarget::Domain(id(&raw, "invalid_domain_id")?),
        data,
    )
    .await
}
async fn account_quota<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<Quota>,
) -> Api<StatusCode> {
    set_quota(
        core,
        headers,
        QuotaTarget::Account(id(&raw, "invalid_account_id")?),
        data,
    )
    .await
}
async fn set_quota<S: Store>(
    core: MailCore<S>,
    headers: HeaderMap,
    target: QuotaTarget,
    data: Payload<Quota>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let limits = payload(data)?;
    work(move || {
        core.set_quota(
            &auth,
            target,
            limits.quota.map(Limit::value).transpose()?,
            limits.daily_limit.map(Limit::value).transpose()?,
        )?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PasswordReset {
    new_password: String,
}

async fn reset_account_password<S: Store>(
    State(core): State<MailCore<S>>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<PasswordReset>,
) -> Api<StatusCode> {
    let client = super::request::client_ip(peer.ip(), &headers)?;
    let session = token(&headers)?;
    let account = id(&raw, "invalid_account_id")?;
    let reset = payload(data)?;
    work(move || {
        let actor = rmail_net::password_attempt(client, || {
            core.reset_account_password(&session, account, &reset.new_password)
        }).map_err(|error| match error {
            rmail_net::PasswordAttemptError::Throttled => super::ApiError(StatusCode::TOO_MANY_REQUESTS,"login_throttled"),
            rmail_net::PasswordAttemptError::Core(other) => other.into(),
        })?;
        tracing::info!(target: "rmail.audit", actor, account, "Administrator reset mail account password");
        Ok(StatusCode::NO_CONTENT)
    }).await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Activation {
    active: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DomainEdit {
    claim_secret: Option<String>,
    previous: String,
    name: String,
    description: String,
}

async fn edit_domain<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<DomainEdit>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let edit = payload(data)?;
    if edit.name != edit.previous {
        super::domain_claim::verify_tenant(&core, &headers, &edit.name, edit.claim_secret.as_deref()).await?;
    }
    work(move || {
        core.edit_domain(&auth, domain, &edit.previous, &edit.name, &edit.description)?;
        Ok(StatusCode::NO_CONTENT)
    }).await
}

async fn domain_state<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<Activation>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let active = payload(data)?.active;
    work(move || {
        core.set_domain_active(&auth, domain, active)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn account_deletion_preview<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<rmail_core::AccountDeletionPreview>> {
    let auth = token(&headers)?;
    let account = id(&raw, "invalid_account_id")?;
    work(move || Ok(Json(core.account_deletion_preview(&auth, account)?))).await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeleteDomain {
    name: String,
    membership: Option<String>,
}

async fn delete_domain<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<DeleteDomain>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let confirmation = payload(data)?;
    work(move || {
        core.delete_domain_if_unchanged(
            &auth,
            domain,
            &confirmation.name,
            confirmation.membership,
        )?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeleteAccount {
    address: String,
}

async fn delete_account<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<DeleteAccount>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let account = id(&raw, "invalid_account_id")?;
    let confirmation = payload(data)?.address;
    work(move || {
        core.delete_account(&auth, account, &confirmation)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn account_state<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<Activation>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let account = id(&raw, "invalid_account_id")?;
    let active = payload(data)?.active;
    work(move || {
        core.set_account_active(&auth, account, active)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn administrators<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    q: Pagination,
) -> Api<Json<DirectoryPage<rmail_core::Administrator>>> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let page = page(q)?;
    work(move || {
        Ok(Json(core.domain_administrators(
            &auth, domain, page.after, page.limit,
        )?))
    })
    .await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GrantAddress {
    address: String,
}
async fn grant_by_address<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<GrantAddress>,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let address = payload(data)?.address;
    work(move || {
        core.grant_domain_admin_by_address(&auth, domain, &address)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn grant<S: Store>(
    State(core): State<MailCore<S>>,
    Path((d, a)): Path<(String, String)>,
    headers: HeaderMap,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let domain = id(&d, "invalid_domain_id")?;
    let account = id(&a, "invalid_account_id")?;
    work(move || {
        core.grant_domain_admin(&auth, domain, account)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
async fn revoke<S: Store>(
    State(core): State<MailCore<S>>,
    Path((d, a)): Path<(String, String)>,
    headers: HeaderMap,
) -> Api<StatusCode> {
    let auth = token(&headers)?;
    let domain = id(&d, "invalid_domain_id")?;
    let account = id(&a, "invalid_account_id")?;
    work(move || {
        core.revoke_domain_admin(&auth, domain, account)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Domain {
    #[serde(default)]
    defer_claim: bool,
    claim_secret: Option<String>,
    dns: Option<super::dns::DnsSettingsInput>,
    account: Option<InitialAccount>,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    quota: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InitialAccount {
    local: String,
    password: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Account {
    local: String,
    password: String,
    #[serde(default)]
    quota: i64,
}
async fn requests<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap) -> Api<Json<Value>> {
    let session = token(&headers)?;
    work(move || {
        let mut requests = Vec::new();
        for (name, secret) in core.domain_requests(&session)? {
            let record = super::domain_claim::challenge(&name, Some(&secret))?.record;
            requests.push(json!({"name": name, "host": record.fqdn, "value": record.value}));
        }
        Ok(Json(json!(requests)))
    }).await
}

async fn verify_request<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap, Path(name): Path<String>) -> Api<Json<Value>> {
    let session = token(&headers)?;
    let lookup = (core.clone(), token(&headers)?, name.clone());
    let secret = work(move || lookup.0.domain_requests(&lookup.1)?.into_iter()
        .find(|(domain, _)| domain == &lookup.2).map(|(_, secret)| secret)
        .ok_or(super::ApiError(StatusCode::NOT_FOUND, "not_found"))).await?;
    super::domain_claim::verify(&name, Some(&secret)).await?;
    work(move || Ok(Json(json!({"id":core.finish_domain_request(&session, name, secret)?})))).await
}

async fn domain<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: Payload<Domain>,
) -> Api<(StatusCode, Json<Value>)> {
    let token = token(&headers)?;
    let d = payload(data)?;
    let proven = super::domain_claim::proven(&core, &headers, &d.name, d.claim_secret.as_deref()).await?;
    let dns = d.dns.map(rmail_core::DnsSettings::try_from).transpose()?;
    work(move || {
        let account = d.account.as_ref().map(|a| (a.local.as_str(), a.password.as_str()));
        let id = core.register_or_defer(&token, &d.name, d.quota, &d.description, dns, account, proven, d.defer_claim)?;
        Ok((StatusCode::CREATED, Json(json!({ "id": id, "pending": !proven }))))
    })
    .await
}
async fn account<S: Store>(
    State(core): State<MailCore<S>>,
    Path(domain): Path<String>,
    headers: HeaderMap,
    data: Payload<Account>,
) -> Api<(StatusCode, Json<Value>)> {
    let token = token(&headers)?;
    let domain = id(&domain, "invalid_domain_id")?;
    let a = payload(data)?;
    work(move || {
        Ok((
            StatusCode::CREATED,
            Json(json!({"id":core.create_account(&token,domain,&a.local,&a.password,a.quota)?})),
        ))
    })
    .await
}
