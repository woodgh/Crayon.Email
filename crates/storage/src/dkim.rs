//! Domain DKIM identities. The storage worker holds the exclusive directory lock.
use super::{Db, DbResult, io_error, publish_file};
use base64::{Engine, engine::general_purpose::STANDARD};
use mail_auth::{
    common::{
        crypto::{Ed25519Key, RsaKey, Sha256},
        headers::HeaderWriter,
    },
    dkim::DkimSigner,
};
use ring::digest::{SHA256, digest};
use rmail_core::{DnsRecord, Error, Id, Result};
use rsa::{
    RsaPrivateKey,
    pkcs8::{DecodePrivateKey, EncodePrivateKey, EncodePublicKey},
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
        let mut stmt = self
            .0
            .prepare(
                "SELECT d.id,d.name FROM domains d JOIN domain_dns s ON s.domain=d.id
             WHERE s.dkim_public IS NOT NULL ORDER BY d.name",
            )
            .db()?;
        let domains = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .db()?;
        for domain in domains {
            let (id, name): (Id, String) = domain.db()?;
            if self.domain_dkim(id, false).is_err() || self.rsa_public(id, &name).is_err() {
                invalid.push(name);
            }
        }
        Ok(invalid)
    }

    /// Published DKIM records: the RSA key (for receivers that do not verify Ed25519 yet) and the Ed25519 key.
    /// `create` makes missing keys; without it a domain that never had a key has none.
    pub(super) fn domain_dkim(&self, domain: Id, create: bool) -> Result<Vec<DnsRecord>> {
        let (name, expected, expected_rsa): (String, Option<Vec<u8>>, Option<Vec<u8>>) = self.0.query_row(
            "SELECT d.name,s.dkim_public,s.rsa_public FROM domains d LEFT JOIN domain_dns s ON s.domain=d.id WHERE d.id=?",
            [domain], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        ).db()?;
        if expected.is_none() && !create {
            return Ok(Vec::new());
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
        let mut records = Vec::with_capacity(2);
        let rsa = match expected_rsa {
            Some(_) => Some(self.rsa_public(domain, &name)?),
            None if create => {
                let (_, public) = load_rsa_key(self.1, &name, true)?;
                self.0
                    .execute(
                        "UPDATE domain_dns SET rsa_public=? WHERE domain=?",
                        (&public, domain),
                    )
                    .db()?;
                Some(public)
            }
            None => None,
        };
        if let Some(public) = rsa {
            records.push(dkim_txt(&name, &rsa_selector(&public), "rsa", &public));
        }
        records.push(dkim_txt(&name, &selector(&public), "ed25519", &public));
        Ok(records)
    }

    /// The saved RSA public key, checked against the key file.
    fn rsa_public(&self, domain: Id, name: &str) -> Result<Vec<u8>> {
        let saved: Option<Vec<u8>> = self
            .0
            .query_row(
                "SELECT rsa_public FROM domain_dns WHERE domain=?",
                [domain],
                |row| row.get(0),
            )
            .optional()
            .db()?
            .flatten();
        let Some(saved) = saved else {
            return Ok(Vec::new());
        };
        let (_, public) = load_rsa_key(self.1, name, false)?;
        if public != saved {
            return Err(Error::Integrity);
        }
        Ok(saved)
    }

    /// Gives every signing domain an RSA key. Domains made before RSA signing only had Ed25519.
    /// A domain whose keys cannot be read is skipped so it does not hold back the others.
    pub(super) fn backfill_rsa_keys(&self) -> Result<()> {
        let domains = self
            .0
            .prepare(
                "SELECT domain FROM domain_dns WHERE dkim_public IS NOT NULL AND rsa_public IS NULL",
            )
            .db()?
            .query_map([], |row| row.get::<_, Id>(0))
            .db()?
            .collect::<rusqlite::Result<Vec<_>>>()
            .db()?;
        let mut result = Ok(());
        for domain in domains {
            if let Err(error) = self.domain_dkim(domain, true) {
                result = Err(error);
            }
        }
        result
    }
}

fn dkim_txt(domain: &str, selector: &str, kind: &str, public: &[u8]) -> DnsRecord {
    let relative = format!("{selector}._domainkey");
    DnsRecord {
        kind: "TXT",
        fqdn: format!("{relative}.{domain}."),
        relative_name: Some(relative),
        value: format!("v=DKIM1; k={kind}; p={}", STANDARD.encode(public)),
        priority: None,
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
/// RSA selectors hash the key: the DER prefix is the same for every 2048-bit key.
fn rsa_selector(public: &[u8]) -> String {
    format!("rs{}", hex::encode(&digest(&SHA256, public).as_ref()[..6]))
}
pub(super) fn key_name(name: &str) -> String {
    format!("dkim-{}.pk8", hex::encode(digest(&SHA256, name.as_bytes())))
}
pub(super) fn rsa_key_name(name: &str) -> String {
    // Same name as the earlier RSA rollout, so keys it already wrote keep working.
    format!("rsa-{}", key_name(name))
}

/// Reads a private key file the storage worker wrote: a regular file no larger than `limit`, private to the owner.
fn read_key_file(path: &Path, limit: u64) -> Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if !meta.is_file() || meta.len() > limit {
                return Err(Error::Integrity);
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o077 != 0 {
                    return Err(Error::Integrity);
                }
            }
            Ok(Some(fs::read(path).map_err(io_error)?))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(e)),
    }
}

/// Writes a new private key through the temporary folder so a crash never leaves half a key.
fn write_key_file(root: &Path, file: &str, der: &[u8]) -> Result<()> {
    let mut staged = tempfile::Builder::new()
        .prefix("stage-")
        .suffix(".tmp")
        .tempfile_in(root.join("temporary"))
        .map_err(io_error)?;
    staged.write_all(der).map_err(io_error)?;
    staged.as_file().sync_all().map_err(io_error)?;
    publish_file(staged, &root.join("keys"), file).map_err(io_error)
}

/// Loads (or makes) the domain's RSA-2048 key. Returns the signer and the DER SubjectPublicKeyInfo for DNS.
fn load_rsa_key(root: &Path, name: &str, create: bool) -> Result<(RsaKey<Sha256>, Vec<u8>)> {
    let file = rsa_key_name(name);
    let der = match read_key_file(&root.join("keys").join(&file), 4096)? {
        Some(der) => der,
        None if create => {
            let private =
                RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 2048).map_err(|_| Error::Storage)?;
            let der = private
                .to_pkcs8_der()
                .map_err(|_| Error::Storage)?
                .as_bytes()
                .to_vec();
            write_key_file(root, &file, &der)?;
            der
        }
        None => return Err(Error::Integrity),
    };
    let public = RsaPrivateKey::from_pkcs8_der(&der)
        .map_err(|_| Error::Integrity)?
        .to_public_key()
        .to_public_key_der()
        .map_err(|_| Error::Integrity)?
        .as_bytes()
        .to_vec();
    // from_key_der needs rustls-pki-types, which storage does not depend on; this takes the same PKCS#8 DER.
    #[allow(deprecated)]
    let key = RsaKey::<Sha256>::from_pkcs8_der(&der).map_err(|_| Error::Integrity)?;
    Ok((key, public))
}
fn load_key(root: &Path, name: &str, create: bool) -> Result<Ed25519Key> {
    let file = key_name(name);
    match read_key_file(&root.join("keys").join(&file), 256)? {
        Some(der) => Ed25519Key::from_pkcs8_der(&der).map_err(|_| Error::Integrity),
        None if create => {
            let der = Ed25519Key::generate_pkcs8().map_err(|_| Error::Storage)?;
            let key = Ed25519Key::from_pkcs8_der(der.as_ref()).map_err(|_| Error::Integrity)?;
            write_key_file(root, &file, der.as_ref())?;
            Ok(key)
        }
        None => Err(Error::Integrity),
    }
}

/// Header fields every signature covers. From is listed twice so adding a second author breaks the signature.
const SIGNED_HEADERS: [&str; 14] = [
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
];

pub(super) fn sign_delivery(
    store: &super::LocalStore,
    domain: &str,
    file: &mut fs::File,
) -> Result<String> {
    let domain = domain.to_owned();
    let query_domain = domain.clone();
    let keys: Option<(Vec<u8>, Option<Vec<u8>>)> = store.dispatch(move |db| {
        db.query_row(
            "SELECT s.dkim_public,s.rsa_public FROM domains d JOIN domain_dns s ON s.domain=d.id
                      WHERE d.name=? AND s.dkim_public IS NOT NULL",
            [query_domain],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .db()
    })?;
    let Some((public, rsa_public)) = keys else {
        return Ok(String::new());
    };
    let root = &store.0.directory.path;
    let key = load_key(root, &domain, false)?;
    if key.public_key() != public {
        return Err(Error::Integrity);
    }
    let signer = DkimSigner::from_key(key)
        .domain(domain.clone())
        .selector(selector(&public))
        .headers(SIGNED_HEADERS);
    let rsa_signer = match rsa_public {
        Some(saved) => {
            let (key, public) = load_rsa_key(root, &domain, false)?;
            if public != saved {
                return Err(Error::Integrity);
            }
            Some(
                DkimSigner::from_key(key)
                    .domain(domain)
                    .selector(rsa_selector(&public))
                    .headers(SIGNED_HEADERS),
            )
        }
        None => None,
    };
    let offset = file.stream_position().map_err(io_error)?;
    let mut reader = BufReader::new(&mut *file);
    let mut stream = signer.sign_streaming();
    let mut rsa_stream = rsa_signer.as_ref().map(|signer| signer.sign_streaming());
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
        stream.write(&line);
        if let Some(rsa) = &mut rsa_stream {
            rsa.write(&line);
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
        stream.write(chunk);
        if let Some(rsa) = &mut rsa_stream {
            rsa.write(chunk);
        }
        reader.consume(len);
    }
    // RSA first: receivers that skip Ed25519 still find a signature they verify.
    let mut signature = match rsa_stream {
        Some(rsa) => rsa.finish().map_err(|_| Error::Integrity)?.to_header(),
        None => String::new(),
    };
    signature.push_str(&stream.finish().map_err(|_| Error::Integrity)?.to_header());
    file.seek(SeekFrom::Start(offset)).map_err(io_error)?;
    Ok(signature)
}
