//! Domain DKIM identities. The storage worker holds the exclusive directory lock.
use super::{Db, DbResult, io_error, publish_file};
use base64::{Engine, engine::general_purpose::STANDARD};
use mail_auth::{
    common::{
        crypto::{DkimKey, Ed25519Key, RsaKey, Sha256},
        headers::HeaderWriter,
    },
    dkim::DkimSigner,
};
use ring::digest::{SHA256, digest};
use ring::signature::KeyPair;
use rmail_core::{DnsRecord, Error, Id, Result};
use rsa::{
    RsaPrivateKey, RsaPublicKey,
    pkcs1::DecodeRsaPublicKey,
    pkcs8::{EncodePrivateKey, EncodePublicKey},
};
use rusqlite::OptionalExtension;
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write},
    path::Path,
};

impl Db<'_> {
    pub(super) fn invalid_dkim_domains(&self) -> Result<Vec<String>> {
        let mut invalid = Vec::new();
        // Snapshots can still use the schema from before RSA keys were introduced.
        let has_rsa: bool = self.0.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('domain_dns') WHERE name='rsa_public')", [], |r| r.get(0)
        ).db()?;
        let mut stmt = self
            .0
            .prepare(
                "SELECT d.id,d.name FROM domains d JOIN domain_dns s ON s.domain=d.id
             WHERE s.dkim_public IS NOT NULL ORDER BY d.name",
            )
            .db()?;
        let domains = stmt
            .query_map([], |row| {
                Ok((row.get::<_, Id>(0)?, row.get::<_, String>(1)?))
            })
            .db()?;
        for domain in domains {
            let (id, name) = domain.db()?;
            let rsa_ok = if has_rsa {
                let expected: Option<Vec<u8>> = self
                    .0
                    .query_row(
                        "SELECT rsa_public FROM domain_dns WHERE domain=?",
                        [id],
                        |r| r.get(0),
                    )
                    .db()?;
                expected.is_none_or(|expected| {
                    rsa_identity(self.1, &name, false).is_ok_and(|(_, key)| key == expected)
                })
            } else {
                true
            };
            if !rsa_ok || self.domain_dkim(id, false).is_err() {
                invalid.push(name);
            }
        }
        Ok(invalid)
    }

    pub(super) fn domain_rsa(&self, domain: Id, create: bool) -> Result<Option<DnsRecord>> {
        let row: Option<(String, Option<Vec<u8>>)> = self.0.query_row(
            "SELECT name,rsa_public FROM domains JOIN domain_dns ON domain=id WHERE id=? AND dkim_public IS NOT NULL",
            [domain], |r| Ok((r.get(0)?, r.get(1)?)),
        ).optional().db()?;
        let Some((name, saved)) = row else {
            return Ok(None);
        };
        let public = match saved {
            Some(public) => {
                if create && rsa_identity(self.1, &name, false)?.1 != public {
                    return Err(Error::Integrity);
                }
                public
            }
            None if create => {
                let (_, public) = rsa_identity(self.1, &name, true)?;
                self.0
                    .execute(
                        "UPDATE domain_dns SET rsa_public=? WHERE domain=?",
                        (&public, domain),
                    )
                    .db()?;
                public
            }
            None => return Ok(None),
        };
        let relative = format!("{}._domainkey", rsa_selector(&public));
        Ok(Some(DnsRecord {
            kind: "TXT",
            fqdn: format!("{relative}.{name}."),
            relative_name: Some(relative),
            value: format!("v=DKIM1; k=rsa; p={}", STANDARD.encode(public)),
            priority: None,
        }))
    }

    pub(super) fn domain_dkim(&self, domain: Id, create: bool) -> Result<Option<DnsRecord>> {
        let (name, expected): (String, Option<Vec<u8>>) = self.0.query_row(
            "SELECT d.name,s.dkim_public FROM domains d LEFT JOIN domain_dns s ON s.domain=d.id WHERE d.id=?",
            [domain], |row| Ok((row.get(0)?, row.get(1)?)),
        ).db()?;
        if expected.is_none() && !create {
            return Ok(None);
        }
        // DNS presentation length including the fixed-size selector and final dot.
        if "rm000000000000._domainkey.".len() + name.len() + 1 > 254 {
            return Err(Error::Invalid);
        }
        let key = load_key(self.1, &name, expected.is_none() && create)?;
        let public = key.public_key();
        if let Some(saved) = expected {
            if saved != public {
                return Err(Error::Integrity);
            }
        } else {
            self.0
                .execute(
                    "UPDATE domain_dns SET dkim_public=? WHERE domain=?",
                    (&public, domain),
                )
                .db()?;
        }
        let relative = format!("{}._domainkey", selector(&public));
        let fqdn = format!("{relative}.{name}.");
        Ok(Some(DnsRecord {
            kind: "TXT",
            fqdn,
            relative_name: Some(relative),
            value: format!("v=DKIM1; k=ed25519; p={}", STANDARD.encode(public)),
            priority: None,
        }))
    }
}

// The database worker owns the directory lock. Only a committed deletion
// leaves a marker, so rolling back a domain never removes its signing key.
pub(super) fn reclaim_domain_key(db: &rusqlite::Connection, root: &Path, name: &str) -> Result<()> {
    let marker = format!("deleted_dkim:{name}");
    let pending: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM settings WHERE key=?1)
        AND NOT EXISTS(SELECT 1 FROM domains WHERE name=?2)",
            (&marker, name),
            |r| r.get(0),
        )
        .db()?;
    if pending {
        let folder = root.join("keys");
        for file in [key_name(name), rsa_key_name(name)] {
            match fs::remove_file(folder.join(file)) {
                Ok(()) => (),
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                Err(error) => return Err(io_error(error)),
            }
        }
        #[cfg(unix)]
        fs::File::open(folder)
            .and_then(|dir| dir.sync_all())
            .map_err(io_error)?;
        db.execute("DELETE FROM settings WHERE key=?", [marker])
            .db()?;
    }
    Ok(())
}

pub(super) fn sweep_domain_key(db: &rusqlite::Connection, root: &Path) -> Result<()> {
    let name: Option<String> = db
        .query_row(
            "SELECT substr(key,14) FROM settings WHERE key GLOB 'deleted_dkim:*' LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()
        .db()?;
    if let Some(name) = name {
        reclaim_domain_key(db, root, &name)?;
    }
    Ok(())
}

fn selector(public: &[u8]) -> String {
    format!("rm{}", hex::encode(&public[..6]))
}
pub(super) fn key_name(name: &str) -> String {
    format!("dkim-{}.pk8", hex::encode(digest(&SHA256, name.as_bytes())))
}
pub(super) fn rsa_key_name(name: &str) -> String {
    format!("rsa-{}", key_name(name))
}
fn rsa_selector(public: &[u8]) -> String {
    format!("rs{}", hex::encode(&digest(&SHA256, public).as_ref()[..6]))
}
fn rsa_identity(root: &Path, name: &str, create: bool) -> Result<(RsaKey<Sha256>, Vec<u8>)> {
    let folder = root.join("keys");
    let filename = rsa_key_name(name);
    let path = folder.join(&filename);
    match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if !meta.is_file() || meta.len() > 8192 {
                return Err(Error::Integrity);
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o077 != 0 {
                    return Err(Error::Integrity);
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound && create => {
            let private =
                RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 2048).map_err(|_| Error::Storage)?;
            let der = private.to_pkcs8_der().map_err(|_| Error::Storage)?;
            let mut staged =
                tempfile::NamedTempFile::new_in(root.join("temporary")).map_err(io_error)?;
            staged.write_all(der.as_bytes()).map_err(io_error)?;
            staged.as_file().sync_all().map_err(io_error)?;
            publish_file(staged, &folder, &filename).map_err(io_error)?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(Error::Integrity),
        Err(e) => return Err(io_error(e)),
    }
    let der = fs::read(path).map_err(io_error)?;
    let pair = ring::signature::RsaKeyPair::from_pkcs8(&der).map_err(|_| Error::Integrity)?;
    let public = RsaPublicKey::from_pkcs1_der(pair.public_key().as_ref())
        .map_err(|_| Error::Integrity)?
        .to_public_key_der()
        .map_err(|_| Error::Integrity)?;
    let key = RsaKey::from_key_der(rustls_pki_types::PrivatePkcs8KeyDer::from(der).into())
        .map_err(|_| Error::Integrity)?;
    Ok((key, public.as_bytes().to_vec()))
}

fn load_key(root: &Path, name: &str, create: bool) -> Result<Ed25519Key> {
    let folder = root.join("keys");
    let file = key_name(name);
    let path = folder.join(&file);
    let key = match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if !meta.is_file() || meta.len() > 256 {
                return Err(Error::Integrity);
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o077 != 0 {
                    return Err(Error::Integrity);
                }
            }
            Ed25519Key::from_pkcs8_der(&fs::read(path).map_err(io_error)?)
                .map_err(|_| Error::Integrity)?
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound && create => {
            let der = Ed25519Key::generate_pkcs8().map_err(|_| Error::Storage)?;
            let key = Ed25519Key::from_pkcs8_der(der.as_ref()).map_err(|_| Error::Integrity)?;
            let mut staged = tempfile::Builder::new()
                .prefix("stage-")
                .suffix(".tmp")
                .tempfile_in(root.join("temporary"))
                .map_err(io_error)?;
            staged.write_all(der.as_ref()).map_err(io_error)?;
            staged.as_file().sync_all().map_err(io_error)?;
            publish_file(staged, &folder, &file).map_err(io_error)?;
            key
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(Error::Integrity),
        Err(e) => return Err(io_error(e)),
    };
    Ok(key)
}

pub(super) fn sign_delivery(
    store: &super::LocalStore,
    domain: &str,
    file: &mut fs::File,
) -> Result<String> {
    let domain = domain.to_owned();
    let query_domain = domain.clone();
    let public: Option<(Vec<u8>, Option<Vec<u8>>)> = store.dispatch(move |db| {
        db.query_row(
            "SELECT s.dkim_public,s.rsa_public FROM domains d JOIN domain_dns s ON s.domain=d.id
                      WHERE d.name=? AND s.dkim_public IS NOT NULL",
            [query_domain],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .db()
    })?;
    let Some((public, rsa_public)) = public else {
        return Ok(String::new());
    };
    let key = load_key(&store.0.directory.path, &domain, false)?;
    if key.public_key() != public {
        return Err(Error::Integrity);
    }
    let mut keys = vec![(DkimKey::from(key), selector(&public))];
    if let Some(expected) = rsa_public {
        let (key, actual) = rsa_identity(&store.0.directory.path, &domain, false)?;
        if actual != expected {
            return Err(Error::Integrity);
        }
        keys.push((DkimKey::from(key), rsa_selector(&actual)));
    }
    // Oversign From so inserting a second author field also invalidates the signature.
    let signers: Vec<_> = keys
        .into_iter()
        .map(|(key, selector)| {
            DkimSigner::from_key(key)
                .domain(domain.as_str())
                .selector(selector)
                .headers([
                    "From",
                    "From",
                    "To",
                    "Cc",
                    "Subject",
                    "Date",
                    "Message-ID",
                    "Reply-To",
                    "Sender",
                    "In-Reply-To",
                    "References",
                    "MIME-Version",
                    "Content-Type",
                    "Content-Transfer-Encoding",
                ])
        })
        .collect();
    let offset = file.stream_position().map_err(io_error)?;
    let mut reader = BufReader::new(&mut *file);
    let mut streams: Vec<_> = signers.iter().map(|s| s.sign_streaming()).collect();
    // Submission caps user headers at 128 KiB. Allow room for the local Received header.
    let mut remaining = 132 * 1024;
    let mut line = Vec::new();
    loop {
        line.clear();
        let bytes = reader
            .by_ref()
            .take(1001)
            .read_until(b'\n', &mut line)
            .map_err(io_error)?;
        if bytes == 0 || bytes > 1000 || bytes > remaining || !line.ends_with(b"\r\n") {
            return Err(Error::Integrity);
        }
        for stream in &mut streams {
            stream.write(&line);
        }
        remaining -= bytes;
        if line == b"\r\n" {
            break;
        }
    }
    loop {
        let chunk = reader.fill_buf().map_err(io_error)?;
        if chunk.is_empty() {
            break;
        }
        let len = chunk.len();
        for stream in &mut streams {
            stream.write(chunk);
        }
        reader.consume(len);
    }
    let mut signature = String::new();
    for stream in streams {
        signature.push_str(&stream.finish().map_err(|_| Error::Integrity)?.to_header());
    }
    file.seek(SeekFrom::Start(offset)).map_err(io_error)?;
    Ok(signature)
}
