//! Stage a consistent control database in queryable, typed D1 tables.
//! The manifest is written last, after all values have been read back from D1.
use super::{DbResult, remote_original::Remote};
use ring::digest::{Context, SHA256};
use rmail_core::{Error, Result};
use rusqlite::{Connection, types::ValueRef};
use serde_json::{Value, json};

fn ident(name: &str) -> Result<String> {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err(Error::Integrity);
    }
    Ok(format!("\"{name}\""))
}

#[derive(Clone)]
struct Relation {
    name: String,
    columns: Vec<String>,
    order: String,
    rowid: bool,
}

fn encoded_columns(names: &[String]) -> String {
    names.iter().map(|c| format!("CASE typeof({c}) WHEN 'null' THEN json_array('n') WHEN 'integer' THEN json_array('i',CAST({c} AS TEXT)) WHEN 'text' THEN json_array('t',{c}) WHEN 'blob' THEN json_array('b',lower(hex({c}))) END")).collect::<Vec<_>>().join(",")
}

fn decoded_columns(width: usize) -> String {
    (0..width).map(|i| {
            let v = format!("json_extract(j.value,'$[{i}][1]')");
            format!("CASE json_extract(j.value,'$[{i}][0]') WHEN 'i' THEN CAST({v} AS INTEGER) WHEN 'b' THEN unhex({v}) WHEN 't' THEN {v} END")
        }).collect::<Vec<_>>().join(",")
}

fn encode_row(row: &rusqlite::Row<'_>, width: usize) -> Result<Vec<Value>> {
    let mut cells = Vec::with_capacity(width);
    for i in 0..width {
        cells.push(match row.get_ref(i).db()? {
            ValueRef::Null => json!(["n"]),
            ValueRef::Integer(n) => json!(["i", n.to_string()]),
            ValueRef::Text(s) => {
                json!(["t", std::str::from_utf8(s).map_err(|_| Error::Integrity)?])
            }
            ValueRef::Blob(b) => json!(["b", hex::encode(b)]),
            ValueRef::Real(_) => return Err(Error::Integrity),
        });
    }
    Ok(cells)
}

impl Relation {
    fn catalog(db: &Connection) -> Result<Vec<Self>> {
        let mut catalog = db.prepare("SELECT name,wr FROM pragma_table_list WHERE schema='main' AND type='table' AND (name NOT GLOB 'sqlite_*' OR name='sqlite_sequence') ORDER BY name='sqlite_sequence',name").db()?;
        let tables = catalog
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))
            .db()?;
        let mut result = Vec::new();
        for table in tables {
            let (name, without_rowid) = table.db()?;
            let mut fields = db
                .prepare("SELECT name,pk FROM pragma_table_info(?) ORDER BY cid")
                .db()?;
            let mut columns = Vec::new();
            let mut primary = Vec::new();
            for field in fields
                .query_map([&name], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
                })
                .db()?
            {
                let (field, pk) = field.db()?;
                columns.push(ident(&field)?);
                if pk != 0 {
                    primary.push((pk, ident(&field)?));
                }
            }
            primary.sort();
            let order = if without_rowid {
                primary
                    .into_iter()
                    .map(|(_, col)| col)
                    .collect::<Vec<_>>()
                    .join(",")
            } else {
                "rowid".into()
            };
            result.push(Self {
                name,
                columns,
                order,
                rowid: !without_rowid,
            });
        }
        Ok(result)
    }

    fn copy(&self, db: &Connection, remote: &Remote, generation: &str) -> Result<(u64, String)> {
        let destination = ident(&format!("crayon_meta_{}", self.name))?;
        let mut names = self.columns.clone();
        if self.rowid {
            names.insert(0, "crayon_source_rowid".into());
        }
        let list = names.join(",");
        remote.query(format!("CREATE TABLE IF NOT EXISTS {destination}(crayon_generation TEXT NOT NULL, crayon_ordinal INTEGER NOT NULL,{list},PRIMARY KEY(crayon_generation,crayon_ordinal))"), json!([]))?;
        let mut fields = self.columns.clone();
        if self.rowid {
            fields.insert(0, "rowid".into());
        }
        let sql = format!(
            "SELECT {} FROM {} ORDER BY {}",
            fields.join(","),
            ident(&self.name)?,
            self.order
        );
        let mut stmt = db.prepare(&sql).db()?;
        let mut rows = stmt.query([]).db()?;
        let mut count = 0_u64;
        let mut digest = Context::new(&SHA256);
        // Encode every value with its storage class. Integers travel as decimal strings
        // so that a JavaScript intermediary cannot round 64-bit identifiers.
        let readback = encoded_columns(&names);
        let expressions = decoded_columns(names.len());
        let put = format!(
            "INSERT INTO {destination}(crayon_generation,crayon_ordinal,{list}) SELECT ?1,CAST(?2 AS INTEGER)+CAST(j.key AS INTEGER),{expressions} FROM json_each(?3) j"
        );
        let get = format!(
            "SELECT json_array({readback}) AS cells FROM {destination} WHERE crayon_generation=?1 AND crayon_ordinal>=CAST(?2 AS INTEGER) AND crayon_ordinal<CAST(?3 AS INTEGER) ORDER BY crayon_ordinal"
        );
        let mut batch = Vec::new();
        let mut bytes = 0;
        loop {
            let row = rows.next().db()?;
            if let Some(row) = row {
                let cells = encode_row(row, names.len())?;
                let encoded = serde_json::to_vec(&cells).map_err(|_| Error::Integrity)?;
                digest.update(&(encoded.len() as u64).to_be_bytes());
                digest.update(&encoded);
                bytes += encoded.len();
                batch.push(cells);
            }
            if !batch.is_empty() && (row.is_none() || batch.len() >= 64 || bytes >= 128 * 1024) {
                let end = count + batch.len() as u64;
                remote.query(
                    put.clone(),
                    json!([
                        generation,
                        count.to_string(),
                        serde_json::to_string(&batch).map_err(|_| Error::Integrity)?
                    ]),
                )?;
                let result = remote.query(
                    get.clone(),
                    json!([generation, count.to_string(), end.to_string()]),
                )?;
                let values = result.as_array().ok_or(Error::Integrity)?;
                if values.len() != batch.len() {
                    return Err(Error::Integrity);
                }
                for (actual, expected) in values.iter().zip(&batch) {
                    let cells: Vec<Value> =
                        serde_json::from_str(actual["cells"].as_str().ok_or(Error::Integrity)?)
                            .map_err(|_| Error::Integrity)?;
                    if cells != *expected {
                        return Err(Error::Integrity);
                    }
                }
                count = end;
                batch.clear();
                bytes = 0;
            }
            if row.is_none() {
                break;
            }
        }
        Ok((count, hex::encode(digest.finish())))
    }
}

pub(super) fn stage(
    db: &Connection,
    remote: &Remote,
    generation: &str,
) -> Result<rmail_core::MetadataStage> {
    let mut manifest = serde_json::Map::new();
    let mut rows = 0_u64;
    for relation in Relation::catalog(db)? {
        let (count, hash) = relation.copy(db, remote, generation)?;
        rows += count;
        manifest.insert(relation.name, json!({"rows":count,"sha256":hash}));
    }
    remote.query("CREATE TABLE IF NOT EXISTS crayon_metadata_stages(generation TEXT PRIMARY KEY,schema_version INTEGER NOT NULL,manifest TEXT NOT NULL,revision TEXT NOT NULL DEFAULT 'initial')".into(), json!([]))?;
    let version: i64 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .db()?;
    remote.query(
        "INSERT INTO crayon_metadata_stages(generation,schema_version,manifest) VALUES(?,CAST(? AS INTEGER),?)".into(),
        json!([
            generation,
            version.to_string(),
            Value::Object(manifest.clone()).to_string()
        ]),
    )?;
    Ok(rmail_core::MetadataStage {
        generation: generation.into(),
        tables: manifest.len(),
        rows,
    })
}

/// The DDL comes from the application-owned source schema. Never execute SQL supplied
/// by a storage provider. FTS shadow tables are derived from the verified content rows.
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Schema {
    version: i64,
    tables: Vec<String>,
    indices: Vec<String>,
}

impl Schema {
    pub(super) fn capture(db: &Connection) -> Result<Self> {
        let mut schema = Self {
            version: db
                .pragma_query_value(None, "user_version", |r| r.get(0))
                .db()?,
            tables: Vec::new(),
            indices: Vec::new(),
        };
        let mut stmt = db.prepare("SELECT s.type,s.sql FROM sqlite_schema s
            WHERE s.sql IS NOT NULL AND s.name NOT GLOB 'sqlite_*'
            AND NOT EXISTS (SELECT 1 FROM pragma_table_list t WHERE t.schema='main' AND t.name=s.tbl_name AND t.type='shadow')
            ORDER BY s.rowid").db()?;
        let mut rows = stmt.query([]).db()?;
        while let Some(row) = rows.next().db()? {
            let kind: String = row.get(0).db()?;
            let sql: String = row.get(1).db()?;
            if kind == "table" {
                schema.tables.push(sql);
            } else {
                schema.indices.push(sql);
            }
        }
        Ok(schema)
    }

    pub(super) fn load(&self, remote: &Remote, generation: &str) -> Result<Connection> {
        let db = Connection::open_in_memory().db()?;
        db.execute_batch("PRAGMA foreign_keys=OFF; PRAGMA temp_store=MEMORY")
            .db()?;
        for sql in &self.tables {
            db.execute_batch(sql).db()?;
        }
        let stages = remote.query(
            "SELECT schema_version,manifest FROM crayon_metadata_stages WHERE generation=?".into(),
            json!([generation]),
        )?;
        let manifest: serde_json::Map<String, Value> =
            serde_json::from_str(stages[0]["manifest"].as_str().ok_or(Error::Integrity)?)
                .map_err(|_| Error::Integrity)?;
        if stages[0]["schema_version"].as_i64() != Some(self.version) {
            return Err(Error::Integrity);
        }
        let relations = Relation::catalog(&db)?;
        if relations.len() != manifest.len() {
            return Err(Error::Integrity);
        }
        let tx = db.unchecked_transaction().db()?;
        for relation in relations {
            if relation.name == "sqlite_sequence" {
                tx.execute("DELETE FROM sqlite_sequence", []).db()?;
            }
            let meta = manifest.get(&relation.name).ok_or(Error::Integrity)?;
            let mut names = relation.columns.clone();
            if relation.rowid {
                names.insert(0, "crayon_source_rowid".into());
            }
            let get = format!(
                "SELECT crayon_ordinal,json_array({}) AS cells FROM {} WHERE crayon_generation=? AND crayon_ordinal>=CAST(? AS INTEGER) ORDER BY crayon_ordinal LIMIT 16",
                encoded_columns(&names),
                ident(&format!("crayon_meta_{}", relation.name))?
            );
            if relation.rowid {
                names[0] = "rowid".into();
            }
            let put = format!(
                "INSERT INTO {}({}) VALUES({})",
                ident(&relation.name)?,
                names.join(","),
                vec!["?"; names.len()].join(",")
            );
            let mut insert = tx.prepare(&put).db()?;
            let mut count = 0_u64;
            let mut hash = Context::new(&SHA256);
            loop {
                let page = remote.query(get.clone(), json!([generation, count.to_string()]))?;
                let page = page.as_array().ok_or(Error::Integrity)?;
                for row in page {
                    if row["crayon_ordinal"].as_u64() != Some(count) {
                        return Err(Error::Integrity);
                    }
                    let cells: Vec<Value> =
                        serde_json::from_str(row["cells"].as_str().ok_or(Error::Integrity)?)
                            .map_err(|_| Error::Integrity)?;
                    let bytes = serde_json::to_vec(&cells).map_err(|_| Error::Integrity)?;
                    hash.update(&(bytes.len() as u64).to_be_bytes());
                    hash.update(&bytes);
                    let values = cells.iter().map(sql_value).collect::<Result<Vec<_>>>()?;
                    insert.execute(rusqlite::params_from_iter(values)).db()?;
                    count += 1;
                }
                if page.len() < 16 {
                    break;
                }
            }
            if meta["rows"].as_u64() != Some(count) || meta["sha256"] != hex::encode(hash.finish())
            {
                return Err(Error::Integrity);
            }
        }
        for sql in &self.indices {
            tx.execute_batch(sql).db()?;
        }
        tx.execute_batch(
            "INSERT INTO message_search(message_search) VALUES('rebuild');
            INSERT INTO address_search(address_search) VALUES('rebuild')",
        )
        .db()?;
        tx.pragma_update(None, "user_version", self.version).db()?;
        tx.commit().db()?;
        db.pragma_update(None, "foreign_keys", true).db()?;
        super::validate_database(&db, super::DatabaseCheck::Full).map_err(|_| Error::Integrity)?;
        super::validate_metadata(&db, self.version).map_err(|_| Error::Integrity)?;
        Ok(db)
    }
}

fn sql_value(cell: &Value) -> Result<rusqlite::types::Value> {
    use rusqlite::types::Value as Sql;
    let text = || cell[1].as_str().ok_or(Error::Integrity);
    match cell[0].as_str() {
        Some("n") => Ok(Sql::Null),
        Some("i") => Ok(Sql::Integer(text()?.parse().map_err(|_| Error::Integrity)?)),
        Some("t") => Ok(Sql::Text(text()?.to_owned())),
        Some("b") => Ok(Sql::Blob(
            hex::decode(text()?).map_err(|_| Error::Integrity)?,
        )),
        _ => Err(Error::Integrity),
    }
}

use std::collections::{BTreeMap, BTreeSet};

struct TableState {
    relation: Relation,
    hashes: Vec<[u8; 32]>,
}

pub(super) struct Primary {
    remote: Remote,
    generation: String,
    revision: String,
    tables: Vec<TableState>,
    manifest: serde_json::Map<String, Value>,
}

impl Relation {
    fn local_fields(&self) -> Vec<String> {
        let mut names = self.columns.clone();
        if self.rowid {
            names.insert(0, "rowid".into());
        }
        names
    }

    fn scan(
        &self,
        db: &Connection,
        mut visit: impl FnMut(usize, Vec<Value>, [u8; 32]) -> Result<()>,
    ) -> Result<String> {
        let names = self.local_fields();
        let mut stmt = db
            .prepare(&format!(
                "SELECT {} FROM {} ORDER BY {}",
                names.join(","),
                ident(&self.name)?,
                self.order
            ))
            .db()?;
        let mut rows = stmt.query([]).db()?;
        let mut table_hash = Context::new(&SHA256);
        let mut ordinal = 0;
        while let Some(row) = rows.next().db()? {
            let cells = encode_row(row, names.len())?;
            let bytes = serde_json::to_vec(&cells).map_err(|_| Error::Integrity)?;
            table_hash.update(&(bytes.len() as u64).to_be_bytes());
            table_hash.update(&bytes);
            let hash = ring::digest::digest(&SHA256, &bytes);
            visit(
                ordinal,
                cells,
                hash.as_ref().try_into().map_err(|_| Error::Integrity)?,
            )?;
            ordinal += 1;
        }
        Ok(hex::encode(table_hash.finish()))
    }
}

impl Primary {
    pub(super) fn open(
        remote: Remote,
        schema: &Schema,
        generation: &str,
    ) -> Result<(Connection, Self)> {
        let get = "SELECT revision,manifest FROM crayon_metadata_stages WHERE generation=?";
        let head = remote.query(get.into(), json!([generation]))?;
        let revision = head[0]["revision"]
            .as_str()
            .ok_or(Error::Integrity)?
            .to_owned();
        let manifest = serde_json::from_str(head[0]["manifest"].as_str().ok_or(Error::Integrity)?)
            .map_err(|_| Error::Integrity)?;
        let db = schema.load(&remote, generation)?;
        if remote.query(get.into(), json!([generation]))? != head {
            return Err(Error::Conflict);
        }
        db.execute_batch("CREATE TEMP TABLE crayon_dirty(name TEXT PRIMARY KEY)")
            .db()?;
        let mut tables = Vec::new();
        for relation in Relation::catalog(&db)? {
            let mut hashes = Vec::new();
            relation.scan(&db, |_, _, hash| {
                hashes.push(hash);
                Ok(())
            })?;
            if relation.name != "sqlite_sequence" {
                for op in ["INSERT", "UPDATE", "DELETE"] {
                    let trigger = ident(&format!("crayon_dirty_{}_{op}", relation.name))?;
                    db.execute_batch(&format!("CREATE TEMP TRIGGER {trigger} AFTER {op} ON main.{} BEGIN INSERT OR IGNORE INTO crayon_dirty VALUES('{}'); END",ident(&relation.name)?, relation.name)).db()?;
                }
            }
            tables.push(TableState { relation, hashes });
        }
        Ok((
            db,
            Self {
                remote,
                generation: generation.into(),
                revision,
                tables,
                manifest,
            },
        ))
    }

    /// All SQL changes made by one mail-store operation become durable in one D1 batch.
    pub(super) fn flush(&mut self, db: &Connection) -> Result<()> {
        let mut dirty = db
            .prepare("SELECT name FROM temp.crayon_dirty")
            .db()?
            .query_map([], |r| r.get::<_, String>(0))
            .db()?
            .collect::<rusqlite::Result<BTreeSet<_>>>()
            .db()?;
        if dirty.is_empty() {
            return Ok(());
        }
        dirty.insert("sqlite_sequence".into());
        let mut batch = vec![json!({
            "sql":"SELECT CASE WHEN EXISTS(SELECT 1 FROM crayon_metadata_stages WHERE generation=? AND revision=?) THEN 1 ELSE abs(-9223372036854775808) END",
            "params":[self.generation,self.revision]})];
        let mut next_hashes = BTreeMap::new();
        let mut manifest = self.manifest.clone();
        for (i, state) in self.tables.iter().enumerate() {
            let rel = &state.relation;
            if !dirty.contains(&rel.name) {
                continue;
            }
            let mut hashes = Vec::new();
            let destination = ident(&format!("crayon_meta_{}", rel.name))?;
            let mut names = rel.local_fields();
            if rel.rowid {
                names[0] = "crayon_source_rowid".into();
            }
            let put = format!(
                "INSERT OR REPLACE INTO {destination}(crayon_generation,crayon_ordinal,{}) SELECT ?1,CAST(?2 AS INTEGER),{} FROM (SELECT ?3 AS value) j",
                names.join(","),
                decoded_columns(names.len())
            );
            let digest = rel.scan(db, |ordinal,cells,hash| {
                if state.hashes.get(ordinal) != Some(&hash) {
                    batch.push(json!({"sql":put,"params":[self.generation,ordinal.to_string(),serde_json::to_string(&cells).map_err(|_|Error::Integrity)?]}));
                }
                hashes.push(hash);
                Ok(())
            })?;
            if hashes.len() < state.hashes.len() {
                batch.push(json!({"sql":format!("DELETE FROM {destination} WHERE crayon_generation=? AND crayon_ordinal>=CAST(? AS INTEGER)"),"params":[self.generation,hashes.len().to_string()]}));
            }
            manifest.insert(
                rel.name.clone(),
                json!({"rows":hashes.len(),"sha256":digest}),
            );
            next_hashes.insert(i, hashes);
        }
        if batch.len() > 1 {
            let revision = uuid::Uuid::new_v4().to_string();
            batch.push(json!({"sql":"UPDATE crayon_metadata_stages SET manifest=?,revision=? WHERE generation=?",
                "params":[Value::Object(manifest.clone()).to_string(),revision,self.generation]}));
            self.remote.batch(&batch)?;
            self.revision = revision;
            self.manifest = manifest;
            for (i, hashes) in next_hashes {
                self.tables[i].hashes = hashes;
            }
        }
        db.execute("DELETE FROM temp.crayon_dirty", []).db()?;
        Ok(())
    }
}
