use crate::spec::Bunker;
use rusqlite::{Connection, Result, params};

pub const DB_PATH: &str = "db/data.db";

pub fn init(salt: &[u8]) {
    let conn = Connection::open(DB_PATH).unwrap();
    // Run init.sql to set up the database.
    conn.execute_batch(include_str!("../db/init.sql")).unwrap();

    insert_bunker(&Bunker {
        id: Some(1),
        date_created: None,
        date_modified: None,
        deleted: None,
        title: "master_salt".to_string(),
        subtitle: None,
        payload: hex::encode(salt.to_vec()),
    }).unwrap();
}

pub fn get_all_bunkers() -> Result<Vec<Bunker>> {
    let conn = Connection::open(DB_PATH)?;
    let mut stmt = conn.prepare("SELECT id, date_created, date_modified, deleted, title, subtitle, payload FROM bunker WHERE deleted IS NULL OR deleted = 0")?;
    let bunkers = stmt
        .query_map([], |row| {
            Ok(Bunker {
                id: row.get(0)?,
                date_created: row.get(1)?,
                date_modified: row.get(2)?,
                deleted: row.get(3).ok(),
                title: row.get(4)?,
                subtitle: row.get(5).ok(),
                payload: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<Bunker>, _>>()?;
    Ok(bunkers)
}

pub fn get_bunker_by_id(id: i32) -> Result<Option<Bunker>> {
    let conn = Connection::open(DB_PATH)?;
    let mut stmt = conn.prepare("SELECT id, date_created, date_modified, deleted, title, subtitle, payload FROM bunker WHERE id = ?1")?;
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        Ok(Some(Bunker {
            id: row.get(0)?,
            date_created: row.get(1)?,
            date_modified: row.get(2)?,
            deleted: row.get(3).ok(),
            title: row.get(4)?,
            subtitle: row.get(5).ok(),
            payload: row.get(6)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn insert_bunker(bunker: &Bunker) -> Result<Bunker> {
    let conn = Connection::open(DB_PATH)?;
    conn.execute(
        "INSERT INTO bunker (title, subtitle, payload, date_created, date_modified, deleted) VALUES (?1, ?2, ?3, datetime('now'), datetime('now'), 0)",
        params![&bunker.title, &bunker.subtitle, &bunker.payload],
    )?;
    let id = conn.last_insert_rowid() as i32;
    get_bunker_by_id(id).map(|opt| opt.unwrap())
}

pub fn update_bunker(id: i32, bunker: &Bunker) -> Result<Option<Bunker>> {
    let conn = Connection::open(DB_PATH)?;
    let affected = conn.execute(
        "UPDATE bunker SET title = ?1, subtitle = ?2, payload = ?3, date_modified = datetime('now') WHERE id = ?4",
        params![&bunker.title, &bunker.subtitle, &bunker.payload, id],
    )?;
    if affected == 0 {
        Ok(None)
    } else {
        get_bunker_by_id(id)
    }
}

pub fn mark_bunker_deleted(id: i32) -> Result<bool> {
    let conn = Connection::open(DB_PATH)?;
    let affected = conn.execute(
        "UPDATE bunker SET deleted = 1, date_modified = datetime('now') WHERE id = ?1",
        params![id],
    )?;
    Ok(affected > 0)
}

pub fn get_master_salt() -> Result<Vec<u8>> {
    let conn = Connection::open(DB_PATH)?;
    let mut stmt = conn.prepare("SELECT payload FROM bunker WHERE title = 'master_salt' and id = 1")?;
    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        let salt_hex: String = row.get(0)?;
        let salt = hex::decode(salt_hex).unwrap();
        Ok(salt)
    } else {
        Err(rusqlite::Error::QueryReturnedNoRows)
    }
}