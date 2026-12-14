//! Prepare a database and select it for durable MIME original storage.
use super::{Api, ApiError, Payload, payload, token, work};
use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{HeaderMap, Request, StatusCode, header},
    routing::post,
};
use rmail_core::{MailCore, Store};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "provider", rename_all = "lowercase", deny_unknown_fields)]
enum Target {
    Postgres {
        project: String,
        credential: String,
    },
    D1 {
        account: String,
        database: String,
        bucket: Option<String>,
        credential: String,
    },
}

pub(super) fn valid_d1_ids(account: &str, database: &str) -> bool {
    account.len() == 32
        && account.bytes().all(|b| b.is_ascii_hexdigit())
        && database.len() == 36
        && database.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

pub(super) fn valid_bucket(bucket: &str) -> bool {
    (3..=63).contains(&bucket.len())
        && !bucket.starts_with('-')
        && !bucket.ends_with('-')
        && bucket
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Target {
    fn request(&self, sql: &str) -> Result<Request<Body>, ApiError> {
        let invalid = || ApiError(StatusCode::BAD_REQUEST, "dbInvalidInput");
        let (url, credential, query) = match self {
            Target::Postgres {
                project,
                credential,
            } => {
                if !(1..=64).contains(&project.len())
                    || !project
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                {
                    return Err(invalid());
                }
                (
                    format!("https://api.supabase.com/v1/projects/{project}/database/query"),
                    credential,
                    json!({"query":sql}),
                )
            }
            Target::D1 {
                account,
                database,
                credential,
                ..
            } => {
                if !valid_d1_ids(account, database) {
                    return Err(invalid());
                }
                (
                    format!(
                        "https://api.cloudflare.com/client/v4/accounts/{account}/d1/database/{database}/query"
                    ),
                    credential,
                    json!({"sql":sql}),
                )
            }
        };
        if credential.trim().is_empty() {
            return Err(invalid());
        }
        Request::post(url)
            .header(
                header::AUTHORIZATION,
                format!("Bearer {}", credential.trim()),
            )
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(query.to_string()))
            .map_err(|_| invalid())
    }
}

async fn check<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: Payload<Target>,
) -> Api<Json<bool>> {
    let session = token(&headers)?;
    let auth_core = core.clone();
    work(move || {
        rmail_core::require(auth_core.is_server_admin(&session)?)?;
        Ok(())
    })
    .await?;
    let target = payload(data)?;
    if let Target::D1 {
        account,
        database,
        bucket: Some(bucket),
        credential,
    } = &target
    {
        if !valid_d1_ids(account, database) || !valid_bucket(bucket) {
            return Err(ApiError(StatusCode::BAD_REQUEST, "dbInvalidInput"));
        }
        let (account, bucket, credential) = (
            account.clone(),
            bucket.clone(),
            credential.trim().to_owned(),
        );
        work(move || super::storage_pilot::check_bucket(&account, &bucket, credential)).await?;
    }
    let mut descriptor = match &target {
        Target::D1 {
            account,
            database,
            bucket,
            ..
        } => json!({"provider":"d1","account":account,"database":database,"bucket":bucket}),
        Target::Postgres { project, .. } => json!({"provider":"postgres","project":project}),
    };
    verify(&target).await?;
    if matches!(
        target,
        Target::D1 {
            bucket: Some(_),
            ..
        }
    ) {
        let client = super::sso::https_client().ok_or_else(failed)?;
        query(
            &client,
            &target,
            include_str!("storage_schema/d1_envelopes.sql"),
        )
        .await?;
    }
    let credential = match target {
        Target::D1 { credential, .. } | Target::Postgres { credential, .. } => credential,
    };
    descriptor["credential"] = Value::String(credential.trim().to_owned());
    let session = token(&headers)?;
    work(move || Ok(core.set_prepared_storage(&session, descriptor.to_string())?)).await?;
    Ok(Json(true))
}

async fn prepared<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Option<Value>>> {
    let session = token(&headers)?;
    let stored = work(move || Ok(core.prepared_storage(&session)?)).await?;
    Ok(Json(
        stored
            .map(|value| serde_json::from_str(&value))
            .transpose()
            .map_err(|_| failed())?,
    ))
}

async fn use_local<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<bool>> {
    let session = token(&headers)?;
    work(move || Ok(core.set_prepared_storage(&session, "null".to_owned())?)).await?;
    Ok(Json(true))
}

async fn verify(target: &Target) -> Result<(), ApiError> {
    let d1 = matches!(target, Target::D1 { .. });
    let (inspect, schema, version) = if d1 {
        (
            "SELECT count(*) AS occupied FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*' AND name NOT GLOB '_cf_*' AND name NOT GLOB 'd1_*' AND name NOT IN ('crayon_pilot_messages','crayon_pilot_folders','crayon_pilot_snapshots')",
            include_str!("storage_schema/d1_v73.sql"),
            "SELECT version FROM berry_schema_version",
        )
    } else {
        (
            "SELECT count(*) AS occupied FROM pg_namespace WHERE nspname='berry_mail'",
            include_str!("storage_schema/postgres_v73.sql"),
            "SELECT version FROM berry_mail.berry_schema_version",
        )
    };
    let original_chunks = if d1 {
        include_str!("../../storage/src/d1_original_chunks.sql")
    } else {
        include_str!("../../storage/src/postgres_original_chunks.sql")
    };
    let client = super::sso::https_client().ok_or_else(failed)?;
    let state = query(&client, target, inspect).await?;
    match first_row(&state, d1)["occupied"].as_i64() {
        Some(0) if d1 => {
            let batch = format!("{schema}\n{original_chunks}\n{version};");
            let reply = query(&client, target, &batch).await?;
            let verified = reply["result"]
                .as_array()
                .and_then(|rows| rows.last())
                .and_then(|row| row["results"][0]["version"].as_i64());
            return if verified == Some(73) {
                Ok(())
            } else {
                Err(failed())
            };
        }
        Some(0) => {
            query(&client, target, schema).await?;
        }
        Some(_) => {}
        None => return Err(failed()),
    }
    let state = query(&client, target, version).await?;
    if first_row(&state, d1)["version"].as_i64() != Some(73) {
        return Err(failed());
    }
    query(&client, target, original_chunks).await?;
    Ok(())
}

fn first_row(result: &Value, d1: bool) -> &Value {
    if d1 {
        &result["result"][0]["results"][0]
    } else {
        &result[0]
    }
}

fn failed() -> ApiError {
    ApiError(StatusCode::BAD_GATEWAY, "dbCheckFailed")
}

async fn query(
    client: &super::sso::HttpsClient,
    target: &Target,
    sql: &str,
) -> Result<Value, ApiError> {
    let request = target.request(sql)?;
    let result: Value = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        let reply = client
            .request(request)
            .await
            .map_err(|_| ApiError(StatusCode::BAD_GATEWAY, "network"))?;
        let status = reply.status();
        if !status.is_success() {
            let code = match status {
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => "dbAccessDenied",
                StatusCode::NOT_FOUND => "dbNotFound",
                StatusCode::BAD_REQUEST => "dbSetupRejected",
                _ => "dbCheckFailed",
            };
            return Err(ApiError(StatusCode::BAD_GATEWAY, code));
        }
        let bytes = axum::body::to_bytes(Body::new(reply.into_body()), 1024 * 1024)
            .await
            .map_err(|_| failed())?;
        serde_json::from_slice(&bytes).map_err(|_| failed())
    })
    .await
    .map_err(|_| ApiError(StatusCode::GATEWAY_TIMEOUT, "dbTimedOut"))??;
    if matches!(target, Target::D1 { .. })
        && (result["success"] != true
            || !result["result"].as_array().is_some_and(|rows| {
                !rows.is_empty() && rows.iter().all(|row| row["success"] == true)
            }))
    {
        return Err(failed());
    }
    Ok(result)
}

pub(super) fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route(
            "/api/system/storage/prepared",
            axum::routing::get(prepared::<S>).delete(use_local::<S>),
        )
        .route(
            "/api/system/storage/pilot",
            post(super::storage_pilot::run::<S>),
        )
        .route("/api/system/storage/initialize", post(check::<S>))
}
