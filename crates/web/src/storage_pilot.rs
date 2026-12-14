//! Copy one authorized mailbox snapshot without changing live delivery or its IMAP identifiers.
use super::{Api, ApiError, Payload, payload, token, work};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use reqwest::blocking::{Client, RequestBuilder, Response};
use rmail_core::{MailCore, Store};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    time::Duration,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    pub account: String,
    pub database: String,
    pub bucket: String,
    pub address: String,
    pub credential: String,
}

fn failed() -> ApiError {
    ApiError(StatusCode::BAD_GATEWAY, "dbCheckFailed")
}
fn invalid() -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, "dbInvalidInput")
}

struct Destination {
    client: Client,
    credential: String,
    database: String,
    bucket: String,
}

impl Destination {
    fn send(&self, request: RequestBuilder) -> Api<Response> {
        let response = request
            .bearer_auth(&self.credential)
            .send()
            .map_err(|_| failed())?;
        match response.status().as_u16() {
            200..=299 => Ok(response),
            401 | 403 => Err(ApiError(StatusCode::BAD_GATEWAY, "dbAccessDenied")),
            404 => Err(ApiError(StatusCode::BAD_GATEWAY, "dbNotFound")),
            _ => Err(failed()),
        }
    }

    fn sql(&self, sql: &str, params: Value) -> Api<Value> {
        let request = self
            .client
            .post(&self.database)
            .json(&json!({"sql":sql,"params":params}));
        let value: Value = self.send(request)?.json().map_err(|_| failed())?;
        if value["success"] != true || value["result"][0]["success"] != true {
            return Err(failed());
        }
        Ok(value["result"][0]["results"].clone())
    }

    fn check_private(&self) -> Api<()> {
        for suffix in ["managed", "custom"] {
            let request = self.client.get(format!("{}/domains/{suffix}", self.bucket));
            let value: Value = self.send(request)?.json().map_err(|_| failed())?;
            let data = &value["result"];
            let private = match suffix {
                "managed" => data["enabled"] == false,
                _ => data["domains"]
                    .as_array()
                    .is_some_and(|items| items.iter().all(|d| d["enabled"] == false)),
            };
            if value["success"] != true || !private {
                return Err(ApiError(StatusCode::BAD_REQUEST, "pilotPrivateBucket"));
            }
        }
        Ok(())
    }

    fn write_verified(&self, key: &str, bytes: Vec<u8>, mime: &str) -> Api<String> {
        let url = format!("{}/objects/{key}", self.bucket);
        let size = bytes.len() as u64;
        let digest = Sha256::digest(&bytes);
        self.send(
            self.client
                .put(&url)
                .header("Content-Type", mime)
                .body(bytes),
        )?;
        let mut check = Sha256::new();
        let count = std::io::copy(
            &mut self.send(self.client.get(url))?.take(size + 1),
            &mut check,
        )
        .map_err(|_| failed())?;
        if count != size || check.finalize() != digest {
            return Err(failed());
        }
        Ok(format!("{digest:x}"))
    }
}

const FOLDERS: &str = "CREATE TABLE IF NOT EXISTS crayon_pilot_folders(snapshot TEXT NOT NULL,account INTEGER NOT NULL,folder INTEGER NOT NULL,address TEXT NOT NULL,name TEXT NOT NULL,next_uid INTEGER NOT NULL,PRIMARY KEY(snapshot,folder))";
const MESSAGES: &str = "CREATE TABLE IF NOT EXISTS crayon_pilot_messages(snapshot TEXT NOT NULL,folder INTEGER NOT NULL,uid INTEGER NOT NULL,flags INTEGER NOT NULL,received INTEGER NOT NULL,sender TEXT NOT NULL,subject TEXT NOT NULL,preview TEXT NOT NULL,raw_key TEXT NOT NULL,body_key TEXT NOT NULL,bytes INTEGER NOT NULL,sha256 TEXT NOT NULL,PRIMARY KEY(snapshot,folder,uid))";
const READY: &str = "CREATE TABLE IF NOT EXISTS crayon_pilot_snapshots(snapshot TEXT PRIMARY KEY,bucket TEXT NOT NULL,folders INTEGER NOT NULL,messages INTEGER NOT NULL)";

fn copy_snapshot(mut source: File, destination: &Destination) -> Api<Value> {
    destination.check_private()?;
    let mut digest = Sha256::new();
    digest.update(destination.bucket.as_bytes());
    digest.update([0]);
    std::io::copy(&mut source, &mut digest).map_err(|_| failed())?;
    source.rewind().map_err(|_| failed())?;
    let snapshot = format!("{:x}", digest.finalize());
    for ddl in [FOLDERS, MESSAGES, READY] {
        destination.sql(ddl, json!([]))?;
    }
    let mut folders = 0;
    let mut messages = 0;
    let mut current = None;
    for item in tar::Archive::new(source).entries().map_err(|_| failed())? {
        let mut item = item.map_err(|_| failed())?;
        let path = item
            .path()
            .map_err(|_| failed())?
            .to_string_lossy()
            .into_owned();
        let parts: Vec<_> = path.split('/').collect();
        let ["folders", folder, name] = parts.as_slice() else {
            return Err(failed());
        };
        let folder: u32 = folder.parse().map_err(|_| failed())?;
        if *name == "folder.json" {
            let data: Value = serde_json::from_reader(item).map_err(|_| failed())?;
            let account = data["account_id"].as_i64().ok_or_else(failed)?;
            let rows = destination.sql("INSERT OR REPLACE INTO crayon_pilot_folders VALUES(?,?,?,?,?,?) RETURNING folder,next_uid",json!([snapshot,account,folder,data["address"],data["folder"],data["next_uid"]]))?;
            if rows[0]["folder"] != folder || rows[0]["next_uid"] != data["next_uid"] {
                return Err(failed());
            }
            current = Some((folder, account));
            folders += 1;
            continue;
        }
        let (expected, account) = current.ok_or_else(failed)?;
        if folder != expected {
            return Err(failed());
        }
        let (uid, flags) = name
            .strip_suffix(".eml")
            .and_then(|n| n.split_once('-'))
            .ok_or_else(failed)?;
        let uid: u32 = uid.parse().map_err(|_| failed())?;
        let flags: u8 = flags.parse().map_err(|_| failed())?;
        let received = item.header().mtime().map_err(|_| failed())?;
        let mut raw = Vec::new();
        item.read_to_end(&mut raw).map_err(|_| failed())?;
        let bytes = raw.len();
        let headers = mail_parser::MessageParser::default().parse_headers(raw.as_slice());
        let subject = headers
            .as_ref()
            .and_then(|m| m.subject())
            .unwrap_or("")
            .to_owned();
        let sender = headers
            .as_ref()
            .and_then(|m| m.from()?.first()?.address())
            .unwrap_or("")
            .to_owned();
        let mut tmp = tempfile::tempfile().map_err(|_| failed())?;
        tmp.write_all(&raw)
            .and_then(|_| tmp.rewind())
            .map_err(|_| failed())?;
        let body = rmail_core::storage_presentation(tmp)?;
        let preview: String = body
            .text
            .as_deref()
            .unwrap_or("")
            .chars()
            .take(160)
            .collect();
        let prefix = format!("crayon-pilot/v1/{snapshot}/{account}/{folder}/{uid}");
        let raw_key = format!("{prefix}/raw.eml");
        let body_key = format!("{prefix}/body.json");
        let sha = destination.write_verified(&raw_key, raw, "message/rfc822")?;
        destination.write_verified(
            &body_key,
            serde_json::to_vec(&body).map_err(|_| failed())?,
            "application/json",
        )?;
        let rows = destination.sql("INSERT OR REPLACE INTO crayon_pilot_messages VALUES(?,?,?,?,?,?,?,?,?,?,?,?) RETURNING uid,flags,sha256",
            json!([snapshot,folder,uid,flags,received,sender,subject,preview,raw_key,body_key,bytes,sha]))?;
        if rows[0]["uid"] != uid || rows[0]["flags"] != flags || rows[0]["sha256"] != sha {
            return Err(failed());
        }
        messages += 1;
    }
    verify_restore(destination, &snapshot)?;
    destination.sql(
        "INSERT OR REPLACE INTO crayon_pilot_snapshots VALUES(?,?,?,?)",
        json!([snapshot, destination.bucket, folders, messages]),
    )?;
    Ok(json!({"snapshot":snapshot,"folders":folders,"messages":messages}))
}

/// Rebuild the source tar in its original order and compare its digest before publication.
/// Listing is paged in D1. Only restoring the message payload performs an R2 read.
fn verify_restore(destination: &Destination, snapshot: &str) -> Api<()> {
    let mut digest = Sha256::new();
    digest.update(destination.bucket.as_bytes());
    digest.update([0]);
    let mut archive = tar::Builder::new(&mut digest);
    let mut last_folder = 0;
    loop {
        let result = destination.sql(
            "SELECT account,folder,address,name,next_uid FROM crayon_pilot_folders WHERE snapshot=? AND folder>? ORDER BY folder LIMIT 50",
            json!([snapshot,last_folder]))?;
        let rows = result.as_array().ok_or_else(failed)?;
        if rows.is_empty() {
            break;
        }
        for row in rows {
            let folder = row["folder"]
                .as_i64()
                .filter(|v| *v > last_folder)
                .ok_or_else(failed)?;
            last_folder = folder;
            let info = serde_json::to_vec(
                &json!({"account_id":row["account"],"address":row["address"],
                "folder":row["name"],"next_uid":row["next_uid"]}),
            )
            .map_err(|_| failed())?;
            append_restored(
                &mut archive,
                &format!("folders/{folder}/folder.json"),
                0,
                info.len() as u64,
                info.as_slice(),
            )?;
            let mut last_uid = 0;
            loop {
                let page = destination.sql(
                    "SELECT uid,flags,received,raw_key,bytes FROM crayon_pilot_messages WHERE snapshot=? AND folder=? AND uid>? ORDER BY uid LIMIT 50",
                    json!([snapshot,folder,last_uid]))?;
                let messages = page.as_array().ok_or_else(failed)?;
                if messages.is_empty() {
                    break;
                }
                for message in messages {
                    let uid = message["uid"]
                        .as_u64()
                        .filter(|v| *v > last_uid)
                        .ok_or_else(failed)?;
                    last_uid = uid;
                    let flags = message["flags"].as_u64().ok_or_else(failed)?;
                    let size = message["bytes"].as_u64().ok_or_else(failed)?;
                    let received = message["received"].as_u64().ok_or_else(failed)?;
                    let key = format!(
                        "crayon-pilot/v1/{snapshot}/{}/{folder}/{uid}/raw.eml",
                        row["account"]
                    );
                    if message["raw_key"] != key {
                        return Err(failed());
                    }
                    let body = destination.send(
                        destination
                            .client
                            .get(format!("{}/objects/{key}", destination.bucket)),
                    )?;
                    append_restored(
                        &mut archive,
                        &format!("folders/{folder}/{uid}-{flags}.eml"),
                        received,
                        size,
                        body.take(size + 1),
                    )?;
                }
            }
        }
    }
    archive.into_inner().map_err(|_| failed())?;
    if format!("{:x}", digest.finalize()) != snapshot {
        return Err(failed());
    }
    Ok(())
}

fn append_restored<W: Write>(
    archive: &mut tar::Builder<W>,
    path: &str,
    time: u64,
    size: u64,
    body: impl Read,
) -> Api<()> {
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o600);
    header.set_size(size);
    header.set_mtime(time);
    archive
        .append_data(&mut header, path, body)
        .map_err(|_| failed())
}

pub(super) fn check_bucket(account: &str, bucket: &str, credential: String) -> Api<()> {
    let store = Destination {
        client: Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| failed())?,
        database: String::new(),
        bucket: format!(
            "https://api.cloudflare.com/client/v4/accounts/{account}/r2/buckets/{bucket}"
        ),
        credential,
    };
    store.check_private()?;
    let key = format!(
        "crayon/v1/check/{}",
        rmail_core::SessionToken::generate().bearer()
    );
    let result = store.write_verified(&key, b"crayon".to_vec(), "application/octet-stream");
    let cleanup = store.send(
        store
            .client
            .delete(format!("{}/objects/{key}", store.bucket)),
    );
    result?;
    cleanup?;
    Ok(())
}

pub(super) async fn run<S: Store>(
    State(core): State<MailCore<S>>,
    headers: HeaderMap,
    data: Payload<Settings>,
) -> Api<Json<Value>> {
    let session = token(&headers)?;
    let cfg = payload(data)?;
    work(move || {
        rmail_core::require(core.is_server_admin(&session)?)?;
        let bucket = cfg.bucket.as_bytes();
        if !super::storage_target::valid_d1_ids(&cfg.account, &cfg.database)
            || !(3..=63).contains(&bucket.len())
            || bucket.starts_with(b"-")
            || bucket.ends_with(b"-")
            || !bucket
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
            || cfg.address.is_empty()
            || cfg.credential.trim().is_empty()
        {
            return Err(invalid());
        }
        let source = core
            .storage_pilot_snapshot(&session, &cfg.address)
            .map_err(|error| match error {
                rmail_core::Error::Missing => {
                    ApiError(StatusCode::NOT_FOUND, "pilotMailboxMissing")
                }
                other => ApiError::from(other),
            })?;
        let base = format!(
            "https://api.cloudflare.com/client/v4/accounts/{}",
            cfg.account
        );
        let destination = Destination {
            client: Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(60))
                .build()
                .map_err(|_| failed())?,
            database: format!("{base}/d1/database/{}/query", cfg.database),
            bucket: format!("{base}/r2/buckets/{}", cfg.bucket),
            credential: cfg.credential,
        };
        Ok(Json(copy_snapshot(source, &destination)?))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    struct Fixture(Child);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn private_snapshot_round_trip_preserves_uids_and_rejects_corrupt_objects() {
        let python = if cfg!(windows) { "python" } else { "python3" };
        let mut server = Fixture(
            Command::new(python)
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/cloudflare_pilot_fixture.py"
                ))
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut port = String::new();
        BufReader::new(server.0.stdout.take().unwrap())
            .read_line(&mut port)
            .unwrap();
        let base = format!("http://127.0.0.1:{}", port.trim());
        let mut destination = Destination {
            client: Client::builder().no_proxy().build().unwrap(),
            database: format!("{base}/query"),
            bucket: format!("{base}/private"),
            credential: "fixture".into(),
        };
        let make_source = || {
            let mut archive = tar::Builder::new(tempfile::tempfile().unwrap());
            let metadata = serde_json::to_vec(&json!({"address":"trial@example.test","account_id":2,"folder":"Inbox","next_uid":83})).unwrap();
            append_restored(
                &mut archive,
                "folders/9/folder.json",
                0,
                metadata.len() as u64,
                metadata.as_slice(),
            )
            .ok()
            .unwrap();
            let mail = b"From: test@example.test\r\nSubject: Trial\r\n\r\nHello\r\n";
            for uid in [1, 82] {
                append_restored(
                    &mut archive,
                    &format!("folders/9/{uid}-1.eml"),
                    1234,
                    mail.len() as u64,
                    mail.as_slice(),
                )
                .ok()
                .unwrap();
            }
            let mut file = archive.into_inner().unwrap();
            file.rewind().unwrap();
            file
        };
        let first = copy_snapshot(make_source(), &destination)
            .ok()
            .expect("private round trip");
        let second = copy_snapshot(make_source(), &destination)
            .ok()
            .expect("retry");
        assert_eq!(first, second);
        assert_eq!(first["messages"], 2);
        destination.bucket = format!("{base}/public");
        assert!(matches!(
            copy_snapshot(make_source(), &destination),
            Err(ApiError(_, "pilotPrivateBucket"))
        ));
        destination.bucket = format!("{base}/corrupt");
        assert!(copy_snapshot(make_source(), &destination).is_err());
        let ready = destination
            .sql(
                "SELECT count(*) AS n FROM crayon_pilot_snapshots",
                json!([]),
            )
            .ok()
            .unwrap();
        assert_eq!(ready[0]["n"], 1);
    }
}
