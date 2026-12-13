//! Encrypt the prepared storage descriptor with a server-local key.
use ring::{
    aead,
    rand::{SecureRandom, SystemRandom},
};
use rmail_core::{Error, Result};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::Path,
};

const PREFIX: &str = "sealed-v1:";

fn key(root: &Path, create: bool) -> Result<aead::LessSafeKey> {
    let dir = root.join("keys");
    let path = dir.join("storage-credential.key");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if create && e.kind() == ErrorKind::NotFound => {
            let mut bytes = vec![0; 32];
            SystemRandom::new()
                .fill(&mut bytes)
                .map_err(|_| Error::Storage)?;
            let mut tmp = tempfile::NamedTempFile::new_in(&dir).map_err(super::io_error)?;
            tmp.write_all(&bytes).map_err(super::io_error)?;
            tmp.as_file().sync_all().map_err(super::io_error)?;
            match tmp.persist_noclobber(&path) {
                Ok(_) => {
                    #[cfg(unix)]
                    fs::File::open(dir)
                        .and_then(|dir| dir.sync_all())
                        .map_err(super::io_error)?;
                    bytes
                }
                Err(e) if e.error.kind() == ErrorKind::AlreadyExists => {
                    fs::read(path).map_err(super::io_error)?
                }
                Err(e) => return Err(super::io_error(e.error)),
            }
        }
        Err(e) => return Err(super::io_error(e)),
    };
    let key = aead::UnboundKey::new(&aead::AES_256_GCM, &bytes).map_err(|_| Error::Integrity)?;
    Ok(aead::LessSafeKey::new(key))
}

pub(super) fn seal(root: &Path, descriptor: &str) -> Result<String> {
    let mut nonce = [0; 12];
    SystemRandom::new()
        .fill(&mut nonce)
        .map_err(|_| Error::Storage)?;
    let mut bytes = descriptor.as_bytes().to_vec();
    key(root, true)?
        .seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::from(PREFIX),
            &mut bytes,
        )
        .map_err(|_| Error::Storage)?;
    Ok(format!(
        "{PREFIX}{}{}",
        hex::encode(nonce),
        hex::encode(bytes)
    ))
}

pub(super) fn open(root: &Path, stored: String) -> Result<String> {
    let Some(encoded) = stored.strip_prefix(PREFIX) else {
        return Ok(stored);
    };
    let mut bytes = hex::decode(encoded).map_err(|_| Error::Integrity)?;
    let (nonce, ciphertext) = bytes.split_at_mut_checked(12).ok_or(Error::Integrity)?;
    let nonce = aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| Error::Integrity)?;
    let plain = key(root, false)?
        .open_in_place(nonce, aead::Aad::from(PREFIX), ciphertext)
        .map_err(|_| Error::Integrity)?;
    String::from_utf8(plain.to_vec()).map_err(|_| Error::Integrity)
}
