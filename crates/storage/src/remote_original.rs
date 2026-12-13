//! Persist immutable MIME originals in the configured provider. The local copy
//! remains available for full server backups and offline integrity checks.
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
}

impl Remote {
    fn parse(descriptor: &str) -> Result<Option<Self>> {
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
        Ok(Some(Self {
            url,
            token: token.to_owned(),
            d1,
        }))
    }

    fn sql(&self, sql: String) -> Result<Value> {
        let body = if self.d1 {
            json!({"sql":sql})
        } else {
            json!({"query":sql})
        };
        let reply = HTTP
            .as_ref()
            .ok_or(Error::Storage)?
            .post(&self.url)
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(|_| Error::Storage)?;
        let value: Value =
            serde_json::from_reader(reply.take(512 * 1024)).map_err(|_| Error::Storage)?;
        if !self.d1 {
            return Ok(value);
        }
        if value["success"] != true || value["result"][0]["success"] != true {
            return Err(Error::Storage);
        }
        Ok(value["result"][0]["results"].clone())
    }

    fn table(&self, name: &str) -> String {
        if self.d1 {
            name.into()
        } else {
            format!("berry_mail.{name}")
        }
    }

    fn settings_key(&self) -> String {
        format!(
            "original-store:{}",
            hex::encode(ring::digest::digest(
                &ring::digest::SHA256,
                self.url.as_bytes()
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

    fn write(&self, id: &str, file: &mut File, size: i64, hash: &[u8]) -> Result<()> {
        let originals = self.table("originals");
        let chunks = self.table("berry_original_chunks");
        let hash_sql = self.blob(hash);
        self.sql(format!(
            "INSERT INTO {originals}(id,bytes,sha256) VALUES('{id}',{size},{hash_sql}) ON CONFLICT(id) DO NOTHING"
        ))?;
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
        Ok(())
    }

    pub(super) fn upload(&self, id: &str, file: &mut File, size: i64, hash: &[u8]) -> Result<()> {
        self.write(id, file, size, hash)?;
        self.read(id, size, hash)?;
        Ok(())
    }

    fn read(&self, id: &str, size: i64, hash: &[u8]) -> Result<File> {
        let mut file = tempfile::tempfile().map_err(io_error)?;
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

/// The caller holds the metadata transaction until every existing original verifies.
pub(super) fn migrate(db: &Connection, root: &Path, descriptor: &str) -> Result<()> {
    let Some(remote) = Remote::parse(descriptor)? else {
        return Ok(());
    };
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
        let ddl = if remote.d1 {
            include_str!("d1_original_chunks.sql")
        } else {
            include_str!("postgres_original_chunks.sql")
        };
        remote.sql(ddl.to_owned())?;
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
    let mut original =
        std::thread::scope(|scope| scope.spawn(|| remote.read(id, size, &hash)).join())
            .map_err(|_| Error::Storage)??;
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
