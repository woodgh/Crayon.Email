//! Preview and publish records with a zone-scoped credential supplied for this request.
use super::{Api, ApiError, Payload, payload, request::id, token, work};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use reqwest::{Client, RequestBuilder};
use rmail_core::{MailCore, Store};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Connect {
    stage: Option<super::domain_connect::Stage>,
    credential: String,
    approved: Option<Value>,
}

fn provider_error() -> ApiError {
    ApiError(StatusCode::BAD_GATEWAY, "cfConnectFailed")
}
async fn call(request: RequestBuilder) -> Result<Value, ApiError> {
    let response = request.send().await.map_err(|_| provider_error())?;
    if !response.status().is_success() {
        return Err(provider_error());
    }
    let body: Value = response.json().await.map_err(|_| provider_error())?;
    if body["success"] != true {
        return Err(provider_error());
    }
    Ok(body)
}

fn content(row: &Value) -> &str {
    row["content"]
        .as_str()
        .unwrap_or("")
        .trim_matches('"')
        .trim_end_matches('.')
}

fn spf(previous: &str, service: &str) -> String {
    let include = format!("include:_spf.{service}");
    let mut terms: Vec<_> = previous.split_ascii_whitespace().collect();
    if terms.is_empty() {
        return format!("v=spf1 {include} -all");
    }
    if !terms
        .iter()
        .any(|term| term.trim_start_matches('+').eq_ignore_ascii_case(&include))
    {
        terms.insert(1, &include);
    }
    terms.join(" ")
}

pub(super) async fn connect<S: Store>(
    State(core): State<MailCore<S>>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    data: Payload<Connect>,
) -> Api<Json<Value>> {
    let session = token(&headers)?;
    let domain = id(&raw, "invalid_domain_id")?;
    let input = payload(data)?;
    let send = matches!(input.stage, Some(super::domain_connect::Stage::Send));
    let (plan, proof) = work(move || {
        let proof = core.ownership_challenge(&session, domain)?;
        let plan = if send { core.prepare_signing_records(&session, domain)? } else { core.dns_plan(&session, domain)? };
        Ok((plan, proof.record))
    })
    .await?;
    publish(
        "https://api.cloudflare.com/client/v4/zones",
        plan,
        proof,
        input,
    )
    .await
}

async fn publish(
    base: &str,
    plan: rmail_core::DnsPlan,
    proof: rmail_core::DnsRecord,
    input: Connect,
) -> Api<Json<Value>> {
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| provider_error())?;
    let credential = input.credential.trim();
    let zones = call(
        client
            .get(base)
            .query(&[("name", &plan.domain)])
            .bearer_auth(credential),
    )
    .await?;
    let zone = zones["result"]
        .as_array()
        .and_then(|rows| {
            rows.iter()
                .find(|r| r["name"] == plan.domain && r["status"] == "active")
        })
        .ok_or_else(provider_error)?;
    let zone_id = zone["id"]
        .as_str()
        .filter(|s| s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(provider_error)?;
    let url = format!("{base}/{zone_id}/dns_records");
    let service = plan
        .service_dns
        .as_ref()
        .map_or("crayon.email", |s| s.domain.as_str());
    let mut desired = Vec::new();
    for record in plan.records.iter().chain(std::iter::once(&proof)) {
        if !matches!(record.kind, "MX" | "TXT") {
            continue;
        }
        let mut row = json!({"type":record.kind,"name":record.fqdn.trim_end_matches('.'),"content":record.value.trim_end_matches('.'),"ttl":3600});
        if let Some(priority) = record.priority {
            row["priority"] = json!(priority);
        }
        desired.push(row);
    }
    if !desired.iter().any(|row| row["type"] == "MX") {
        return Err(ApiError(StatusCode::CONFLICT, "cfNoMx"));
    }
    desired.push(json!({"type":"TXT","name":plan.domain,"content":spf("", service),"ttl":3600}));
    desired.push(json!({"type":"TXT","name":format!("_dmarc.{}",plan.domain),"content":"v=DMARC1; p=none","ttl":3600}));
    if let Some(stage) = input.stage {
        desired.retain(|row| {
            let receive = row["type"] == "MX" || row["name"] == proof.fqdn.trim_end_matches('.');
            match stage {
                super::domain_connect::Stage::Receive => receive,
                super::domain_connect::Stage::Send => !receive,
            }
        });
    }
    let mut deletes = Vec::new();
    let mut posts = Vec::new();
    let mut patches = Vec::new();
    let mut changes = Vec::new();
    for mut row in desired {
        let kind = row["type"].as_str().unwrap_or_default();
        let name = row["name"].as_str().unwrap_or_default();
        let result = call(
            client
                .get(&url)
                .query(&[("type", kind), ("name", name), ("per_page", "100")])
                .bearer_auth(credential),
        )
        .await?;
        if result["result_info"]["total_pages"].as_u64().unwrap_or(1) > 1 {
            return Err(provider_error());
        }
        let policy = content(&row).starts_with("v=spf1");
        let dmarc = content(&row).starts_with("v=DMARC1");
        let existing: Vec<_> = result["result"]
            .as_array()
            .ok_or_else(provider_error)?
            .iter()
            .filter(|r| {
                r["name"] == name
                    && r["type"] == kind
                    && (!policy
                        || content(r)
                            .split_ascii_whitespace()
                            .next()
                            .is_some_and(|v| v.eq_ignore_ascii_case("v=spf1")))
                    && (!dmarc || content(r).starts_with("v=DMARC1"))
            })
            .collect();
        if kind == "MX" {
            let mut kept = false;
            for old in existing {
                if !kept
                    && content(old).eq_ignore_ascii_case(content(&row))
                    && old["priority"] == row["priority"]
                {
                    kept = true;
                    continue;
                }
                deletes.push(json!({"id":old["id"]}));
                changes.push(json!({"before":old["content"],"after":null,"name":name,"type":kind}));
            }
            if kept {
                continue;
            }
        } else if let Some(old) = existing.first() {
            if existing.len() != 1 {
                return Err(ApiError(StatusCode::CONFLICT, "cfDnsConflict"));
            }
            if dmarc {
                continue;
            }
            if policy {
                let previous = content(old);
                if previous.contains('"') {
                    return Err(ApiError(StatusCode::CONFLICT, "cfDnsConflict"));
                }
                row["content"] = json!(spf(previous, service));
            }
            if content(old) == content(&row) {
                continue;
            }
            if !policy {
                return Err(ApiError(StatusCode::CONFLICT, "cfDnsConflict"));
            }
            changes.push(json!({"before":old["content"],"after":row["content"],"name":row["name"],"type":"TXT"}));
            patches.push(json!({"id":old["id"],"content":row["content"]}));
            continue;
        }
        changes.push(
            json!({"before":null,"after":row["content"],"name":row["name"],"type":row["type"]}),
        );
        posts.push(row);
    }
    changes.sort_by_cached_key(Value::to_string);
    let preview = json!(changes);
    if let Some(approved) = input.approved {
        if approved != preview {
            return Err(ApiError(StatusCode::CONFLICT, "cfDnsConflict"));
        }
        if !changes.is_empty() {
            call(
                client
                    .post(format!("{url}/batch"))
                    .bearer_auth(credential)
                    .json(&json!({"deletes":deletes,"posts":posts,"patches":patches})),
            )
            .await?;
        }
    }
    Ok(Json(preview))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        routing::{get, post},
    };
    use std::sync::{Arc, Mutex};

    #[tokio::test]
    async fn preview_requires_approval_before_batch_publication() {
        let batches = Arc::new(Mutex::new(Vec::new()));
        let written = batches.clone();
        let zone = "a".repeat(32);
        let records = format!("/zones/{zone}/dns_records");
        let app = Router::new()
            .route("/zones", get(move || async move {Json(json!({"success":true,"result":[{"name":"example.test","status":"active","id":zone}]}))}))
            .route(&records, get(|| async {Json(json!({"success":true,"result":[]}))}))
            .route(&format!("{records}/batch"), post(move |Json(batch): Json<Value>| async move {
                written.lock().unwrap().push(batch);
                Json(json!({"success":true}))
            }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/zones", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        let run = |approved| {
            let record = |kind, name: &str, value: &str, priority| rmail_core::DnsRecord {
                kind,
                fqdn: name.into(),
                relative_name: None,
                value: value.into(),
                priority,
            };
            let plan = rmail_core::DnsPlan {
                ttl_seconds: 3600,
                service_dns: None,
                domain: "example.test".into(),
                active: true,
                settings: None,
                records: vec![
                    record("MX", "example.test.", "mail.crayon.email.", Some(10)),
                    record(
                        "TXT",
                        "selector._domainkey.example.test.",
                        "fixture-key",
                        None,
                    ),
                ],
                ownership: None,
                forwarding_ownership: None,
                verification: None,
            };
            publish(
                &base,
                plan,
                record("TXT", "_rmail-verify.example.test.", "fixture-proof", None),
                Connect {
                    stage: None,
                    credential: "test".into(),
                    approved,
                },
            )
        };
        let preview = run(None).await.ok().unwrap().0;
        assert_eq!(preview.as_array().unwrap().len(), 5);
        assert!(run(Some(json!([]))).await.is_err());
        assert!(batches.lock().unwrap().is_empty());
        assert!(run(Some(preview)).await.is_ok());
        assert_eq!(
            batches.lock().unwrap()[0]["posts"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
        task.abort();
    }

    #[test]
    fn spf_preserves_existing_senders_and_is_idempotent() {
        let original = "v=spf1 ip4:192.0.2.1 include:relay.example ~all";
        let expected = "v=spf1 include:_spf.crayon.email ip4:192.0.2.1 include:relay.example ~all";
        assert_eq!(spf(original, "crayon.email"), expected);
        assert_eq!(spf(expected, "crayon.email"), expected);
        assert_eq!(
            spf("", "crayon.email"),
            "v=spf1 include:_spf.crayon.email -all"
        );
    }
}
