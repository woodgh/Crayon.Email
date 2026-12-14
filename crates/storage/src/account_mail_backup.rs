//! Export stored messages without including authentication data or server configuration.
use super::{DbResult, Error, File, LocalStore, Result, backup, original_name};
use rusqlite::{Connection, OpenFlags};
use std::io::{self, Seek};

impl LocalStore {
    pub(super) fn export_account_mail(&self, actor: i64, period: Option<(i64, i64)>, address: Option<&str>) -> Result<File> {
        let root = &self.0.directory.path;
        let guard = backup::originals_lock(root).map_err(|_| Error::Storage)?;
        guard.lock_shared().map_err(|_| Error::Storage)?;
        let mut db = Connection::open_with_flags(
            root.join("database/mailserver.db"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .db()?;
        let tx = db.transaction().db()?;
        let mut stmt = tx.prepare("SELECT a.local || '@' || d.name,m.id,m.name,e.uid,e.original,e.internal_date,e.flags,o.bytes,o.sha256,m.next_uid,a.id
            FROM accounts a JOIN domains d ON d.id=a.domain JOIN mailboxes m ON m.account=a.id
            LEFT JOIN entries e ON e.mailbox=m.id AND (?2 IS NULL OR (e.internal_date >= ?2 AND e.internal_date < ?3))
            LEFT JOIN originals o ON o.id=e.original
            JOIN web_mail_creators c ON c.account=a.id AND c.creator=?1
            WHERE (?4 IS NULL OR a.local || '@' || d.name = ?4 COLLATE NOCASE) AND a.invited=0 AND (a.owner=?1 OR a.domain IN (SELECT domain FROM registered_domains WHERE principal=?1))
            ORDER BY a.id,m.id,e.uid").db()?;
        let (start, until) = period.unzip();
        let mut rows = stmt.query(rusqlite::params![actor, start, until, address]).db()?;
        let mut archive = tar::Builder::new(tempfile::tempfile().map_err(|_| Error::Storage)?);
        let mut last_folder = None;
        while let Some(row) = rows.next().db()? {
            let folder: i64 = row.get(1).db()?;
            if last_folder != Some(folder) {
                let mut metadata = serde_json::json!({
                    "address": row.get::<_,String>(0).db()?, "folder": row.get::<_,String>(2).db()?
                });
                if address.is_some() {
                    metadata["next_uid"] = row.get::<_,i64>(9).db()?.into();
                    metadata["account_id"] = row.get::<_,i64>(10).db()?.into();
                }
                let info = serde_json::to_vec(&metadata)
                .map_err(|_| Error::Storage)?;
                append(
                    &mut archive,
                    &format!("folders/{folder}/folder.json"),
                    info.len() as u64,
                    0,
                    &info[..],
                )?;
                last_folder = Some(folder);
            }
            if let Some(uid) = row.get::<_, Option<u32>>(3).db()? {
                let original: String = row.get(4).db()?;
                if !original_name(&original) {
                    return Err(Error::Integrity);
                }
                let mut file = File::open(root.join("messages").join(original))
                    .map_err(|_| Error::Integrity)?;
                let size: i64 = row.get(7).db()?;
                let hash: Option<Vec<u8>> = row.get(8).db()?;
                super::verify_original_file(&mut file, size, hash.as_deref())?;
                let time: i64 = row.get(5).db()?;
                let flags: u8 = row.get(6).db()?;
                append(
                    &mut archive,
                    &format!("folders/{folder}/{uid}-{flags}.eml"),
                    size as u64,
                    time.max(0) as u64,
                    file,
                )?;
            }
        }
        if address.is_some() && last_folder.is_none() { return Err(Error::Missing); }
        let mut file = archive.into_inner().map_err(|_| Error::Storage)?;
        file.rewind().map_err(|_| Error::Storage)?;
        Ok(file)
    }
}
fn append(
    archive: &mut tar::Builder<File>,
    path: &str,
    size: u64,
    time: u64,
    body: impl io::Read,
) -> Result<()> {
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o600);
    header.set_size(size);
    header.set_mtime(time);
    archive
        .append_data(&mut header, path, body)
        .map_err(|_| Error::Storage)
}
