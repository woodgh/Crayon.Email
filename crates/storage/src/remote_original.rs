//! Persist immutable MIME originals in the configured provider. The local copy
//! is retained for chunk stores; R2-backed originals are fetched on demand.
use super::{Db, DbResult, io_error, original_name, storage_secret, verify_original_file};
use reqwest::blocking::Client;
use rmail_core::{Error, Records, Result};
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    path::Path,
    sync::LazyLock,
    time::Duration,
};

const PART: usize = 32 * 1024;
static HTTP: LazyLock<Option<Client>> = LazyLock::new(|| {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .ok()
});

pub(super) struct Remote {
    url: String,
    token: String,
    d1: bool,
    bucket: Option<String>,
}

impl Remote {
    pub(super) fn current_d1(db: &Connection, root: &Path, account: &str, database: &str, bucket: &str) -> Result<Self> {
        let descriptor = Db(db, root).prepared_storage()?.ok_or(Error::Invalid)?;
        let config: Value = serde_json::from_str(&descriptor).map_err(|_| Error::Integrity)?;
        if config["provider"] != "d1" || config["account"] != account || config["database"] != database || config["bucket"] != bucket {
            return Err(Error::Invalid);
        }
        Self::parse(&descriptor)?.ok_or(Error::Invalid)
    }

    pub(super) fn parse(descriptor: &str) -> Result<Option<Self>> {
        let config: Value = serde_json::from_str(descriptor).map_err(|_| Error::Integrity)?;
        let Some(token) = config["credential"].as_str() else {
            return Ok(None);
        };
        let string = |key: &str| config[key].as_str().ok_or(Error::Integrity);
        let d1 = string("provider")? == "d1";
        let url = if d1 {
            let account = string("account")?;
            let database = string("database")?;
            if account.len() != 32
                || !account.bytes().all(|b| b.is_ascii_hexdigit())
                || !original_name(database)
            {
                return Err(Error::Invalid);
            }
            format!(
                "https://api.cloudflare.com/client/v4/accounts/{account}/d1/database/{database}/query"
            )
        } else {
            let project = string("project")?;
            if string("provider")? != "postgres"
                || project.is_empty()
                || !project
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            {
                return Err(Error::Invalid);
            }
            format!("https://api.supabase.com/v1/projects/{project}/database/query")
        };
        let bucket = if let Some(name) = config["bucket"].as_str() {
            if !d1
                || !(3..=63).contains(&name.len())
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            {
                return Err(Error::Invalid);
            }
            Some(format!(
                "https://api.cloudflare.com/client/v4/accounts/{}/r2/buckets/{name}/objects",
                string("account")?
            ))
        } else {
            None
        };
        #[cfg(test)]
        let (url, bucket) = match config["fixture_port"].as_u64().and_then(|p| u16::try_from(p).ok()) {
            Some(port) => (format!("http://127.0.0.1:{port}/query"), Some(format!("http://127.0.0.1:{port}/private/objects"))),
            None => (url, bucket),
        };
        Ok(Some(Self {
            bucket,
            url,
            token: token.to_owned(),
            d1,
        }))
    }

    fn sql(&self, sql: String) -> Result<Value> {
        self.query(sql, json!([]))
    }

    pub(super) fn query(&self, sql: String, params: Value) -> Result<Value> {
        let body = if self.d1 {
            json!({"sql":sql,"params":params})
        } else {
            json!({"query":sql})
        };
        let value = self.request(&body)?;
        if !self.d1 {
            return Ok(value);
        }
        if value["success"] != true || value["result"][0]["success"] != true {
            return Err(Error::Storage);
        }
        Ok(value["result"][0]["results"].clone())
    }

    fn request(&self, body: &Value) -> Result<Value> {
        let reply = HTTP
            .as_ref()
            .ok_or(Error::Storage)?
            .post(&self.url)
            .bearer_auth(&self.token)
            .json(body)
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(|_| Error::Storage)?;
        let value: Value =
            serde_json::from_reader(reply.take(48 * 1024 * 1024)).map_err(|_| Error::Storage)?;
        Ok(value)
    }

    pub(super) fn batch(&self, statements: &[Value]) -> Result<()> {
        let result = self.request(&json!({"batch": statements}))?;
        if result["success"] != true || !result["result"].as_array().is_some_and(|rows|
            rows.len() == statements.len() && rows.iter().all(|r| r["success"] == true)) {
            return Err(Error::Storage);
        }
        Ok(())
    }

    fn table(&self, name: &str) -> String {
        if self.d1 {
            name.into()
        } else {
            format!("berry_mail.{name}")
        }
    }

    pub(super) fn settings_key(&self) -> String {
        format!(
            "original-store:{}",
            hex::encode(ring::digest::digest(
                &ring::digest::SHA256,
                self.bucket
                    .as_ref()
                    .map(|b| format!("{}:{b}", self.url))
                    .as_deref()
                    .unwrap_or(&self.url)
                    .as_bytes()
            ))
        )
    }

    fn blob(&self, bytes: &[u8]) -> String {
        let text = hex::encode(bytes);
        if self.d1 {
            format!("X'{text}'")
        } else {
            format!("decode('{text}','hex')")
        }
    }

    fn write(&self, id: &str, file: &mut File, size: i64, hash: &[u8]) -> Result<Option<String>> {
        let originals = self.table("originals");
        let chunks = self.table("berry_original_chunks");
        let hash_sql = self.blob(hash);
        self.sql(format!(
            "INSERT INTO {originals}(id,bytes,sha256) VALUES('{id}',{size},{hash_sql}) ON CONFLICT(id) DO NOTHING"
        ))?;
        if let Some(bucket) = &self.bucket {
            let raw = file.try_clone().map_err(io_error)?;
            let client = HTTP.as_ref().ok_or(Error::Storage)?;
            client
                .put(format!("{bucket}/crayon/v1/{id}/raw.eml"))
                .bearer_auth(&self.token)
                .header("Content-Type", "message/rfc822")
                .body(reqwest::blocking::Body::sized(raw, size as u64))
                .send()
                .and_then(|r| r.error_for_status())
                .map_err(|_| Error::Storage)?;
            file.rewind().map_err(io_error)?;
            let envelope = rmail_core::MailEnvelope::read(file.try_clone().map_err(io_error)?)?;
            file.rewind().map_err(io_error)?;
            self.query(
                "INSERT OR REPLACE INTO crayon_mail_envelopes(original,summary) VALUES(?,?)".into(),
                json!([
                    id,
                    serde_json::to_string(&envelope).map_err(|_| Error::Integrity)?
                ]),
            )?;
            let preview =
                match rmail_core::storage_presentation(file.try_clone().map_err(io_error)?) {
                    Err(Error::Invalid | Error::Size) => rmail_core::MessagePreview::default(),
                    result => result?,
                };
            let body = serde_json::to_vec(&preview).map_err(|_| Error::Integrity)?;
            let digest = hex::encode(ring::digest::digest(&ring::digest::SHA256, &body));
            client
                .put(format!("{bucket}/crayon/v1/{id}/body.json"))
                .bearer_auth(&self.token)
                .header("Content-Type", "application/json")
                .body(body)
                .send()
                .and_then(|r| r.error_for_status())
                .map_err(|_| Error::Storage)?;
            return Ok(Some(digest));
        }
        let mut remaining = usize::try_from(size).map_err(|_| Error::Integrity)?;
        let mut part = 0;
        let mut buf = vec![0; PART];
        while remaining > 0 {
            let n = remaining.min(PART);
            file.read_exact(&mut buf[..n]).map_err(io_error)?;
            let blob = self.blob(&buf[..n]);
            self.sql(format!(
                "INSERT INTO {chunks}(original,part,content) VALUES('{id}',{part},{blob}) ON CONFLICT(original,part) DO NOTHING"
            ))?;
            remaining -= n;
            part += 1;
        }
        Ok(None)
    }

    pub(super) fn upload(
        &self,
        id: &str,
        file: &mut File,
        size: i64,
        hash: &[u8],
    ) -> Result<Option<String>> {
        let body_hash = self.write(id, file, size, hash)?;
        self.read(id, size, hash)?;
        Ok(body_hash)
    }

    pub(super) fn read_for_maintenance(&self, id: &str, size: i64, hash: &[u8]) -> Result<File> {
        // Offline commands may be called from inside the server's async runtime.
        std::thread::scope(|scope| scope.spawn(|| self.read(id, size, hash)).join())
            .map_err(|_| Error::Storage)?
    }

    fn read(&self, id: &str, size: i64, hash: &[u8]) -> Result<File> {
        let mut file = tempfile::tempfile().map_err(io_error)?;
        if let Some(bucket) = &self.bucket {
            let response = HTTP
                .as_ref()
                .ok_or(Error::Storage)?
                .get(format!("{bucket}/crayon/v1/{id}/raw.eml"))
                .bearer_auth(&self.token)
                .send()
                .and_then(|r| r.error_for_status())
                .map_err(|_| Error::Storage)?;
            std::io::copy(&mut response.take(size as u64 + 1), &mut file).map_err(io_error)?;
            file.rewind().map_err(io_error)?;
            verify_original_file(&mut file, size, Some(hash))?;
            return Ok(file);
        }
        let encode = if self.d1 {
            "hex(content)"
        } else {
            "encode(content,'hex')"
        };
        let table = self.table("berry_original_chunks");
        let length = usize::try_from(size).map_err(|_| Error::Integrity)?;
        for part in 0..length.div_ceil(PART) {
            let row = self.sql(format!(
                "SELECT {encode} AS chunk FROM {table} WHERE original='{id}' AND part={part}"
            ))?;
            let bytes = hex::decode(row[0]["chunk"].as_str().ok_or(Error::Integrity)?)
                .map_err(|_| Error::Integrity)?;
            file.write_all(&bytes).map_err(io_error)?;
        }
        file.rewind().map_err(io_error)?;
        verify_original_file(&mut file, size, Some(hash))?;
        Ok(file)
    }
}

fn location(db: &Connection, root: &Path, id: &str) -> Result<Option<Remote>> {
    if !original_name(id) {
        return Err(Error::Integrity);
    }
    let raw: Option<String> = db.query_row("SELECT target.value FROM settings link JOIN settings target ON target.key=link.value WHERE link.key=?", [format!("original-target:{id}")], |r|r.get(0)).optional().db()?;
    raw.map(|value| Remote::parse(&storage_secret::open(root, value)?)?.ok_or(Error::Integrity))
        .transpose()
}

pub(super) fn object_store(db: &Connection, root: &Path, id: &str) -> Result<Option<Remote>> {
    Ok(location(db, root, id)?.filter(|remote| remote.bucket.is_some()))
}

/// Read a regular local original if present; otherwise fetch verified remote bytes
/// into an anonymous temporary file. Never repopulate the messages directory.
pub(super) fn maintenance_original(db: &Connection, root: &Path, id: &str) -> Result<File> {
    if !original_name(id) {
        return Err(Error::Integrity);
    }
    let path = root.join("messages").join(id);
    match path.symlink_metadata() {
        Ok(metadata) if metadata.is_file() => File::open(path).map_err(io_error),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let remote = location(db, root, id)?.ok_or(Error::Integrity)?;
            let (size, hash): (i64, Vec<u8>) = db.query_row(
                "SELECT bytes,sha256 FROM originals WHERE id=?", [id], |r| Ok((r.get(0)?,r.get(1)?)),
            ).db()?;
            remote.read_for_maintenance(id, size, &hash)
        }
        _ => Err(Error::Integrity),
    }
}

/// The caller holds the metadata transaction until every existing original verifies.
pub(super) fn migrate(db: &Connection, root: &Path, descriptor: &str) -> Result<()> {
    let Some(remote) = Remote::parse(descriptor)? else {
        return Ok(());
    };
    if remote.bucket.is_some() {
        // Activating object storage affects future originals only.
        let key = remote.settings_key();
        db.execute("INSERT OR REPLACE INTO settings(key,value) SELECT ?,value FROM settings WHERE key='prepared_storage'", [&key]).db()?;
        return Ok(());
    }
    let key = remote.settings_key();
    let mut query = db.prepare("SELECT o.id,o.bytes,o.sha256 FROM originals o
        LEFT JOIN settings s ON s.key='original-target:'||o.id WHERE s.value IS NOT ? ORDER BY o.id").db()?;
    let originals = query
        .query_map([&key], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Option<Vec<u8>>>(2)?,
            ))
        })
        .db()?;
    for row in originals {
        let (id, size, hash) = row.db()?;
        let mut file = open(db, root, &id)?;
        let (actual, digest) = super::digest_stream(&mut file, None).map_err(io_error)?;
        if i64::try_from(actual).ok() != Some(size)
            || hash.as_deref().is_some_and(|h| h != digest.as_ref())
        {
            return Err(Error::Integrity);
        }
        file.rewind().map_err(io_error)?;
        remote.upload(&id, &mut file, size, digest.as_ref())?;
        db.execute(
            "UPDATE originals SET sha256=? WHERE id=? AND sha256 IS NULL",
            rusqlite::params![digest.as_ref(), id],
        )
        .db()?;
        db.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES(?,?)",
            [&format!("original-target:{id}"), &key],
        )
        .db()?;
    }
    db.execute("INSERT OR REPLACE INTO settings(key,value) SELECT ?,value FROM settings WHERE key='prepared_storage'", [&key]).db()?;
    Ok(())
}

/// Process one MIME original per request. The store worker serializes this with delivery.
pub(super) fn migrate_local_object(
    db: &mut Connection, root: &Path, account: &str, database: &str, bucket: &str, after: &str,
) -> Result<Option<String>> {
    if !after.is_empty() && !original_name(after) { return Err(Error::Invalid); }
    let remote = Remote::current_d1(db, root, account, database, bucket)?;
    let key = remote.settings_key();
    let row: Option<(String, i64, Option<Vec<u8>>)> = db.query_row(
        "SELECT id,bytes,sha256 FROM originals WHERE id>? AND NOT EXISTS
         (SELECT 1 FROM settings WHERE key='original-target:'||originals.id) ORDER BY id LIMIT 1",
        [after], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional().db()?;
    let Some((id, size, expected)) = row else { return Ok(None); };
    if !original_name(&id) { return Err(Error::Integrity); }
    let mut file = maintenance_original(db, root, &id)?;
    let (actual, digest) = super::digest_stream(&mut file, None).map_err(io_error)?;
    if Some(size) != i64::try_from(actual).ok() || expected.as_deref().is_some_and(|h| h != digest.as_ref()) {
        return Err(Error::Integrity);
    }
    file.rewind().map_err(io_error)?;
    let prior = remote.query(
        "SELECT bytes,lower(hex(sha256)) AS hash FROM originals WHERE id=?".into(), json!([id]),
    )?;
    if let Some(row) = prior.as_array().ok_or(Error::Integrity)?.first()
        && (row["bytes"] != size || row["hash"] != hex::encode(digest.as_ref())) {
        return Err(Error::Integrity);
    }
    let body_hash = remote.upload(&id, &mut file, size, digest.as_ref())?.ok_or(Error::Integrity)?;
    let tx = db.transaction().db()?;
    tx.execute("UPDATE originals SET sha256=? WHERE id=?", rusqlite::params![digest.as_ref(), id]).db()?;
    for (setting, value) in [
        (format!("original-target:{id}"), &key),
        (format!("body-sha256:{id}"), &body_hash),
    ] {
        tx.execute("INSERT OR REPLACE INTO settings(key,value) VALUES(?,?)", rusqlite::params![setting,value]).db()?;
    }
    tx.commit().db()?;
    // The control database still serves local accounts and folders. Keep the source
    // until the complete storage cutover, including its restart checks, succeeds.
    Ok(Some(id))
}

pub(super) fn reserve(db: &mut Connection, root: &Path, id: &str) -> Result<Option<Remote>> {
    let Some(descriptor) = Db(db, root).prepared_storage()? else {
        return Ok(None);
    };
    let Some(remote) = Remote::parse(&descriptor)? else {
        return Ok(None);
    };
    let key = remote.settings_key();
    // Durable cleanup intent for interrupted uploads or a subsequent failed local commit.
    let registered: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM settings WHERE key=?)",
            [&key],
            |r| r.get(0),
        )
        .db()?;
    if !registered {
        let ddl = if remote.bucket.is_some() {
            include_str!("d1_object_store.sql")
        } else if remote.d1 {
            include_str!("d1_original_chunks.sql")
        } else {
            include_str!("postgres_original_chunks.sql")
        };
        for statement in ddl.split(';').filter(|s| !s.trim().is_empty()) {
            remote.sql(statement.to_owned())?;
        }
    }
    let tx = db.transaction().db()?;
    tx.execute("INSERT OR REPLACE INTO settings(key,value) SELECT ?,value FROM settings WHERE key='prepared_storage'", [&key]).db()?;
    tx.execute(
        "INSERT INTO settings(key,value) VALUES(?,?)",
        [format!("original-target:{id}"), key],
    )
    .db()?;
    tx.execute("INSERT INTO file_gc(id) VALUES(?)", [id]).db()?;
    tx.commit().db()?;
    Ok(Some(remote))
}

pub(super) fn envelopes(
    db: &Connection,
    root: &Path,
    ids: &[String],
) -> Result<std::collections::HashMap<String, rmail_core::MailEnvelope>> {
    use std::collections::HashMap;
    let mut envelopes = HashMap::new();
    let mut groups: HashMap<String, (Remote, Vec<&String>)> = HashMap::new();
    for id in ids {
        if let Some(remote) = location(db, root, id)?.filter(|r| r.bucket.is_some()) {
            groups
                .entry(remote.settings_key())
                .or_insert_with(|| (remote, Vec::new()))
                .1
                .push(id);
        } else {
            let file = File::open(root.join("messages").join(id)).map_err(io_error)?;
            envelopes.insert(id.clone(), rmail_core::MailEnvelope::read(file)?);
        }
    }
    for (remote, keys) in groups.into_values() {
        let rows = remote.query("SELECT original,summary FROM crayon_mail_envelopes WHERE original IN (SELECT value FROM json_each(?))".into(),json!([serde_json::to_string(&keys).map_err(|_|Error::Invalid)?]))?;
        for row in rows.as_array().ok_or(Error::Integrity)? {
            let id = row["original"].as_str().ok_or(Error::Integrity)?;
            let summary = serde_json::from_str(row["summary"].as_str().ok_or(Error::Integrity)?)
                .map_err(|_| Error::Integrity)?;
            envelopes.insert(id.to_owned(), summary);
        }
    }
    Ok(envelopes)
}

pub(super) fn preview(
    db: &Connection,
    root: &Path,
    id: &str,
) -> Result<Option<rmail_core::MessagePreview>> {
    let expected: Option<String> = db
        .query_row(
            "SELECT value FROM settings WHERE key=?",
            [format!("body-sha256:{id}")],
            |r| r.get(0),
        )
        .optional()
        .db()?;
    let Some(expected) = expected else {
        return Ok(None);
    };
    let remote = location(db, root, id)?.ok_or(Error::Integrity)?;
    let Some(bucket) = remote.bucket else {
        return Ok(None);
    };
    let response = HTTP
        .as_ref()
        .ok_or(Error::Storage)?
        .get(format!("{bucket}/crayon/v1/{id}/body.json"))
        .bearer_auth(&remote.token)
        .send()
        .map_err(|_| Error::Storage)?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    response
        .error_for_status()
        .map_err(|_| Error::Storage)?
        .take(rmail_system::MESSAGE_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    let actual = hex::encode(ring::digest::digest(&ring::digest::SHA256, &bytes));
    if actual != expected {
        return Err(Error::Integrity);
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| Error::Integrity)
}

pub(super) fn open(db: &Connection, root: &Path, id: &str) -> Result<File> {
    if let Some(remote) = location(db, root, id)? {
        let (size, hash): (i64, Vec<u8>) = db
            .query_row("SELECT bytes,sha256 FROM originals WHERE id=?", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .db()?;
        return remote.read(id, size, &hash);
    }
    File::open(root.join("messages").join(id)).map_err(|_| Error::Integrity)
}

pub(super) fn restore_cache(
    db: &Connection,
    root: &Path,
    id: &str,
    size: i64,
    hash: Option<Vec<u8>>,
) -> Result<bool> {
    let Some(remote) = location(db, root, id)? else {
        return Ok(false);
    };
    let hash = hash.ok_or(Error::Integrity)?;
    // Startup can be called directly from an asynchronous server runtime.
    let mut original = remote.read_for_maintenance(id, size, &hash)?;
    let dir = root.join("messages");
    let mut staging = tempfile::NamedTempFile::new_in(&dir).map_err(io_error)?;
    std::io::copy(&mut original, staging.as_file_mut()).map_err(io_error)?;
    staging.as_file().sync_all().map_err(io_error)?;
    staging
        .persist(dir.join(id))
        .map_err(|e| io_error(e.error))?;
    #[cfg(unix)]
    File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(io_error)?;
    Ok(true)
}

pub(super) fn remove(db: &Connection, root: &Path, id: &str) -> Result<()> {
    if let Some(remote) = location(db, root, id)? {
        if let Some(bucket) = &remote.bucket {
            for object in ["raw.eml", "body.json"] {
                let response = HTTP
                    .as_ref()
                    .ok_or(Error::Storage)?
                    .delete(format!("{bucket}/crayon/v1/{id}/{object}"))
                    .bearer_auth(&remote.token)
                    .send()
                    .map_err(|_| Error::Storage)?;
                if !response.status().is_success()
                    && response.status() != reqwest::StatusCode::NOT_FOUND
                {
                    return Err(Error::Storage);
                }
            }
        }
        db.execute(
            "DELETE FROM settings WHERE key=?",
            [format!("body-sha256:{id}")],
        )
        .db()?;
        remote.sql(format!(
            "DELETE FROM {} WHERE id='{id}'",
            remote.table("originals")
        ))?;
        db.execute(
            "DELETE FROM settings WHERE key=?",
            [format!("original-target:{id}")],
        )
        .db()?;
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod object_tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    pub(crate) struct Fixture(Child);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    pub(crate) fn fixture() -> (Fixture, u16) {
        let python = if cfg!(windows) { "python" } else { "python3" };
        let mut server = Fixture(
            Command::new(python)
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../web/tests/cloudflare_pilot_fixture.py"
                ))
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut port = String::new();
        BufReader::new(server.0.stdout.take().unwrap())
            .read_line(&mut port)
            .unwrap();
        let port = port.trim().parse::<u16>().unwrap();
        let remote = test_remote(port);

        for sql in include_str!("d1_object_store.sql").split(';').filter(|s| !s.trim().is_empty()) {
            remote.sql(sql.into()).unwrap();
        }
        (server, port)
    }

    fn test_remote(port: u16) -> Remote {
        Remote {
            url: format!("http://127.0.0.1:{port}/query"),
            token: "fixture".into(),
            d1: true,
            bucket: Some(format!("http://127.0.0.1:{port}/private/objects")),
        }
    }

    #[test]
    fn new_original_writes_d1_envelope_and_r2_body_and_raw() {
        let (_server, port) = fixture();
        let remote = test_remote(port);
        let bucket = remote.bucket.as_ref().unwrap();
        let id = "a6da6df4-7648-43d9-9c42-e5b79c2ad2ba";
        let bytes =
            b"From: User <user@example.test>\r\nSubject: New message\r\n\r\nObject body\r\n";
        let hash = ring::digest::digest(&ring::digest::SHA256, bytes);
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(bytes).unwrap();
        file.rewind().unwrap();
        let body_hash = remote
            .upload(id, &mut file, bytes.len() as i64, hash.as_ref())
            .unwrap()
            .unwrap();
        let envelope = remote
            .query(
                "SELECT summary FROM crayon_mail_envelopes WHERE original=?".into(),
                json!([id]),
            )
            .unwrap();
        let summary: rmail_core::MailEnvelope =
            serde_json::from_str(envelope[0]["summary"].as_str().unwrap()).unwrap();
        assert_eq!(summary.subject.as_deref(), Some("New message"));
        let response = HTTP
            .as_ref()
            .unwrap()
            .get(format!("{bucket}/crayon/v1/{id}/body.json"))
            .send()
            .unwrap()
            .bytes()
            .unwrap();
        assert_eq!(
            hex::encode(ring::digest::digest(&ring::digest::SHA256, &response)),
            body_hash
        );
        let body: rmail_core::MessagePreview = serde_json::from_slice(&response).unwrap();
        assert_eq!(body.text.unwrap().trim(), "Object body");
    }
}
