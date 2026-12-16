//! DNS hosted by crayon.email: the customer points the domain's nameservers at a
//! zone in the operator's Cloudflare account, and every mail record is then kept there.
use super::cloudflare_dns::{Approval, ZONES, call, publish};
use super::{Api, ApiError, request::id, token, work};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use reqwest::Client;
use rmail_core::{MailCore, Store};
use serde::Serialize;
use serde_json::{Value, json};
use std::time::Duration;

/// The operator's Cloudflare account that holds customer zones.
struct Operator {
    token: String,
    account: String,
}

/// Reads `CRAYON_CLOUDFLARE_TOKEN_FILE` and `CRAYON_CLOUDFLARE_ACCOUNT_ID`; hosting is off without both.
fn operator() -> Option<Operator> {
    let token = std::fs::read_to_string(std::env::var_os("CRAYON_CLOUDFLARE_TOKEN_FILE")?).ok()?;
    let account = std::env::var("CRAYON_CLOUDFLARE_ACCOUNT_ID").ok()?;
    let valid = account.len() == 32 && account.bytes().all(|c| c.is_ascii_hexdigit());
    let token = token.trim().to_owned();
    (valid && !token.is_empty()).then_some(Operator { token, account })
}

#[derive(Serialize, Debug, PartialEq)]
pub(super) struct Hosted {
    /// `none` before the customer asks, `pending` until the nameservers point here, then `active`.
    state: &'static str,
    name_servers: Vec<String>,
    /// Mail records are in the zone.
    applied: bool,
    /// Why the records could not be put in the zone, when they could not.
    problem: Option<&'static str>,
}

fn failed(_: ApiError) -> ApiError {
    ApiError(StatusCode::BAD_GATEWAY, "hostedDnsFailed")
}

fn client() -> Result<Client, ApiError> {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| ApiError(StatusCode::BAD_GATEWAY, "hostedDnsFailed"))
}

async fn find(
    client: &Client,
    base: &str,
    operator: &Operator,
    name: &str,
) -> Result<Option<Value>, ApiError> {
    let zones = call(
        client
            .get(base)
            .query(&[("name", name), ("account.id", operator.account.as_str())])
            .bearer_auth(&operator.token),
    )
    .await
    .map_err(failed)?;
    Ok(zones["result"]
        .as_array()
        .and_then(|rows| rows.iter().find(|zone| zone["name"] == name))
        .cloned())
}

fn summary(zone: Option<&Value>) -> Hosted {
    let Some(zone) = zone else {
        return Hosted {
            state: "none",
            name_servers: Vec::new(),
            applied: false,
            problem: None,
        };
    };
    let name_servers = zone["name_servers"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let state = if zone["status"] == "active" {
        "active"
    } else {
        "pending"
    };
    Hosted {
        state,
        name_servers,
        applied: false,
        problem: None,
    }
}

/// The zone for `plan.domain`, created on first request with the existing records imported.
async fn begin(base: &str, operator: &Operator, name: &str) -> Result<Hosted, ApiError> {
    let client = client()?;
    if let Some(zone) = find(&client, base, operator, name).await? {
        return Ok(summary(Some(&zone)));
    }
    let created = call(
        client
            .post(base)
            .bearer_auth(&operator.token)
            .json(&json!({"name": name, "account": {"id": operator.account}, "type": "full", "jump_start": true})),
    )
    .await
    .map_err(failed)?;
    Ok(summary(Some(&created["result"])))
}

/// Where the zone stands; once it is active, the mail records are put in it.
async fn check(
    base: &str,
    operator: &Operator,
    plan: rmail_core::DnsPlan,
    proof: rmail_core::DnsRecord,
) -> Result<Hosted, ApiError> {
    let client = client()?;
    let zone = find(&client, base, operator, &plan.domain).await?;
    let mut hosted = summary(zone.as_ref());
    if hosted.state == "active" {
        match publish(base, plan, proof, &operator.token, Approval::Always).await {
            Ok(_) => hosted.applied = true,
            Err(ApiError(_, code)) => hosted.problem = Some(code),
        }
    }
    Ok(hosted)
}

pub(super) async fn status<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Option<Hosted>>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let (plan, proof) = work(move || {
        let plan = core.dns_plan(&session, domain)?;
        let proof = core.ownership_challenge(&session, domain)?;
        Ok((plan, proof.record))
    })
    .await?;
    let Some(operator) = operator() else {
        return Ok(Json(None));
    };
    Ok(Json(Some(check(ZONES, &operator, plan, proof).await?)))
}

pub(super) async fn start<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Api<Json<Hosted>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let plan = work(move || Ok(core.dns_plan(&session, domain)?)).await?;
    let operator = operator().ok_or(ApiError(StatusCode::NOT_FOUND, "hostedDnsOff"))?;
    Ok(Json(begin(ZONES, &operator, &plan.domain).await?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        routing::{get, post},
    };
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    };

    #[tokio::test]
    async fn creates_the_zone_once_and_fills_it_when_the_nameservers_move() {
        let zone = "b".repeat(32);
        let created = Arc::new(AtomicBool::new(false));
        let active = Arc::new(AtomicBool::new(false));
        let batches = Arc::new(Mutex::new(Vec::new()));
        let row = {
            let (created, active, zone) = (created.clone(), active.clone(), zone.clone());
            move || {
                if !created.load(Ordering::SeqCst) {
                    return json!([]);
                }
                let status = if active.load(Ordering::SeqCst) {
                    "active"
                } else {
                    "pending"
                };
                json!([{"id": zone, "name": "example.test", "status": status,
                    "name_servers": ["ana.ns.cloudflare.com", "bob.ns.cloudflare.com"]}])
            }
        };
        let list = row.clone();
        let made = created.clone();
        let written = batches.clone();
        let records = format!("/zones/{zone}/dns_records");
        let app = Router::new()
            .route(
                "/zones",
                get(move || async move { Json(json!({"success": true, "result": list()})) }).post(
                    move |Json(body): Json<Value>| async move {
                        assert_eq!(body["jump_start"], true);
                        made.store(true, Ordering::SeqCst);
                        Json(json!({"success": true, "result": row()[0]}))
                    },
                ),
            )
            .route(
                &records,
                get(|| async { Json(json!({"success": true, "result": []})) }),
            )
            .route(
                &format!("{records}/batch"),
                post(move |Json(batch): Json<Value>| async move {
                    written.lock().unwrap().push(batch);
                    Json(json!({"success": true}))
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/zones", listener.local_addr().unwrap());
        let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let operator = Operator {
            token: "test".into(),
            account: "c".repeat(32),
        };
        let record = |kind, name: &str, value: &str, priority| rmail_core::DnsRecord {
            kind,
            fqdn: name.into(),
            relative_name: None,
            value: value.into(),
            priority,
        };
        let plan = || rmail_core::DnsPlan {
            ttl_seconds: 3600,
            service_dns: None,
            domain: "example.test".into(),
            active: true,
            settings: None,
            records: vec![record(
                "MX",
                "example.test.",
                "mail.crayon.email.",
                Some(10),
            )],
            ownership: None,
            forwarding_ownership: None,
            verification: None,
        };
        let proof = || record("TXT", "_crayon-verify.example.test.", "fixture-proof", None);

        let none = check(&base, &operator, plan(), proof()).await.ok().unwrap();
        assert_eq!(none.state, "none");
        let first = begin(&base, &operator, "example.test").await.ok().unwrap();
        assert_eq!((first.state, first.name_servers.len()), ("pending", 2));
        assert_eq!(
            begin(&base, &operator, "example.test").await.ok().unwrap(),
            first
        );
        let waiting = check(&base, &operator, plan(), proof()).await.ok().unwrap();
        assert!(waiting.state == "pending" && !waiting.applied);
        assert!(batches.lock().unwrap().is_empty());

        active.store(true, Ordering::SeqCst);
        let done = check(&base, &operator, plan(), proof()).await.ok().unwrap();
        assert!(done.state == "active" && done.applied && done.problem.is_none());
        assert_eq!(
            batches.lock().unwrap()[0]["posts"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
        task.abort();
    }
}
