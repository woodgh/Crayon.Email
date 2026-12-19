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
        bucket: String,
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
    fn credential(&self) -> &str {
        match self {
            Target::Postgres { credential, .. } | Target::D1 { credential, .. } => credential,
        }
    }

    /// A blank token means "keep the saved one". It is reused only for the same provider and
    /// target, so the stored token never has to be sent back to the browser.
    fn reuse_saved(&mut self, saved: Option<&str>) {
        let Some(saved) = saved.and_then(|value| serde_json::from_str::<Value>(value).ok()) else {
            return;
        };
        let same = match &*self {
            Target::Postgres { project, .. } => saved["provider"] == "postgres" && saved["project"] == project.as_str(),
            Target::D1 { account, database, bucket, .. } => {
                saved["provider"] == "d1"
                    && saved["account"].as_str().is_some_and(|value| value.eq_ignore_ascii_case(account))
                    && saved["database"].as_str().is_some_and(|value| value.eq_ignore_ascii_case(database))
                    && saved["bucket"] == bucket.as_str()
            }
        };
        if let (true, Some(stored)) = (same, saved["credential"].as_str()) {
            match self {
                Target::Postgres { credential, .. } | Target::D1 { credential, .. } => *credential = stored.to_owned(),
            }
        }
    }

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
    let mut target = payload(data)?;
    if target.credential().trim().is_empty() {
        let session = token(&headers)?;
        let reader = core.clone();
        let saved = work(move || Ok(reader.prepared_storage(&session)?)).await?;
        target.reuse_saved(saved.as_deref());
    }
    if let Target::D1 {
        account,
        database,
        bucket,
        credential,
    } = &mut target
    {
        if !valid_d1_ids(account, database) || !valid_bucket(bucket) {
            return Err(ApiError(StatusCode::BAD_REQUEST, "dbInvalidInput"));
        }
        database.make_ascii_lowercase();
        account.make_ascii_lowercase();
        let (account, bucket, credential) = (
            account.clone(),
            bucket.clone(),
            credential.trim().to_owned(),
        );
        work(move || super::storage_pilot::check_bucket(&account, &bucket, credential))
            .await
            .map_err(|err| match err.1 {
                "dbCheckFailed" => ApiError(err.0, "r2CheckFailed"),
                "dbAccessDenied" => ApiError(err.0, "r2AccessDenied"),
                "dbNotFound" => ApiError(err.0, "r2NotFound"),
                _ => err,
            })?;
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
    let credential = match target {
        Target::D1 { credential, .. } | Target::Postgres { credential, .. } => credential,
    };
    descriptor["credential"] = Value::String(credential.trim().to_owned());
    let session = token(&headers)?;
    work(move || Ok(core.set_prepared_storage(&session, descriptor.to_string())?))
        .await
        .map_err(|err| match err.0 {
            StatusCode::INTERNAL_SERVER_ERROR => ApiError(err.0, "storageSaveFailed"),
            _ => err,
        })?;
    Ok(Json(true))
}

async fn reveal_saved<S: Store>(State(core): State<MailCore<S>>, headers: HeaderMap, data: Payload<Target>) -> Api<axum::response::Response> {
    let session = token(&headers)?;
    let mut target = payload(data)?;
    work(move || {
        target.reuse_saved(core.prepared_storage(&session)?.as_deref());
        if target.credential().is_empty() { return Err(ApiError(StatusCode::NOT_FOUND, "not_found")); }
        Ok(super::secret_response(target.credential().to_owned()))
    }).await
}

async fn prepared<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
) -> Api<Json<Option<Value>>> {
    let session = token(&headers)?;
    let stored = work(move || Ok(core.prepared_storage(&session)?)).await?;
    let mut descriptor: Option<Value> = stored
        .map(|value| serde_json::from_str(&value))
        .transpose()
        .map_err(|_| failed())?;
    // The browser learns only that a token is saved, never the token itself.
    if let Some(Value::Object(fields)) = descriptor.as_mut() {
        let saved = fields.remove("credential").and_then(|value| value.as_str().map(|token| !token.is_empty())).unwrap_or(false);
        fields.insert("saved".into(), Value::Bool(saved));
    }
    Ok(Json(descriptor))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MigrationStep {
    account: String,
    database: String,
    bucket: String,
    after: String,
}

async fn migrate<S: Store>(
    State(core): State<MailCore<S>>, headers: HeaderMap, data: Payload<MigrationStep>,
) -> Api<Json<Option<String>>> {
    let session = token(&headers)?;
    let step = payload(data)?;
    work(move || Ok(Json(core.migrate_local_original(&session, step.account, step.database, step.bucket, step.after)?))).await
}

async fn stage_metadata<S: Store>(
    State(core): State<MailCore<S>>, headers: HeaderMap, data: Payload<MigrationStep>,
) -> Api<Json<rmail_core::MetadataStage>> {
    let session = token(&headers)?;
    let step = payload(data)?;
    work(move || Ok(Json(core.stage_control_metadata(&session, step.account, step.database, step.bucket)?))).await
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
    let client = super::sso::https_client().ok_or_else(failed)?;
    if matches!(target, Target::D1 { .. }) {
        let schema = include_str!("../../storage/src/d1_object_store.sql");
        for statement in schema.split(';').filter(|s| !s.trim().is_empty()) {
            query(&client, target, statement).await?;
        }
        query(&client, target, "SELECT o.id,o.bytes,o.sha256,e.summary FROM originals o JOIN crayon_mail_envelopes e ON o.id=e.original LIMIT 0").await?;
        return Ok(());
    }

    let state = query(
        &client,
        target,
        "SELECT count(*) AS occupied FROM pg_namespace WHERE nspname='berry_mail'",
    )
    .await?;
    match state[0]["occupied"].as_i64() {
        Some(0) => {
            query(
                &client,
                target,
                include_str!("storage_schema/postgres_v73.sql"),
            )
            .await?;
        }
        Some(_) => {}
        None => return Err(failed()),
    }
    let state = query(
        &client,
        target,
        "SELECT version FROM berry_mail.berry_schema_version",
    )
    .await?;
    if state[0]["version"].as_i64() != Some(73) {
        return Err(failed());
    }
    query(
        &client,
        target,
        include_str!("../../storage/src/postgres_original_chunks.sql"),
    )
    .await?;
    Ok(())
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
    let result = request_json(client, request).await?;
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

async fn request_json(client: &super::sso::HttpsClient, request: Request<Body>) -> Result<Value, ApiError> {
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
    Ok(result)
}

mod usage;

pub(super) fn routes<S: Store>() -> Router<MailCore<S>> {
    Router::new()
        .route("/api/system/storage/secret", post(reveal_saved::<S>))
        .route("/api/system/storage/usage", axum::routing::get(usage::read::<S>))
        .route(
            "/api/system/storage/prepared",
            axum::routing::get(prepared::<S>).delete(use_local::<S>),
        )
        .route(
            "/api/system/storage/pilot",
            post(super::storage_pilot::run::<S>),
        )
        .route("/api/system/storage/migrate/metadata", post(stage_metadata::<S>))
        .route("/api/system/storage/migrate", post(migrate::<S>))
        .route("/api/system/storage/initialize", post(check::<S>))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d1(bucket: &str) -> Target {
        Target::D1 {
            account: "A".repeat(32),
            database: "0123abcd-0000-0000-0000-000000000000".into(),
            bucket: bucket.into(),
            credential: String::new(),
        }
    }

    #[test]
    fn a_blank_token_reuses_the_saved_one_only_for_the_same_target() {
        let saved = json!({"provider":"d1","account":"a".repeat(32),"database":"0123abcd-0000-0000-0000-000000000000",
            "bucket":"mail","credential":"secret"}).to_string();
        let mut same = d1("mail");
        same.reuse_saved(Some(&saved));
        assert_eq!(same.credential(), "secret");
        let mut other_bucket = d1("other");
        other_bucket.reuse_saved(Some(&saved));
        assert_eq!(other_bucket.credential(), "");
        let mut postgres = Target::Postgres { project: "abc".into(), credential: String::new() };
        postgres.reuse_saved(Some(&saved));
        assert_eq!(postgres.credential(), "");
    }
}
