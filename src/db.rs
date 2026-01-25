use crate::crypto;
use crate::spec::Bunker;
use aes_gcm::{Aes256Gcm, Key};
use rusqlite::{Connection, Result, params};

pub const DB_PATH: &str = "db/data.db";

pub fn init() {
    let conn = Connection::open(DB_PATH).unwrap();
    // Run init.sql to set up the database.
    conn.execute_batch(include_str!("../db/init.sql")).unwrap();

    let key = crypto::generate_random_bytes(32);
    let salt = crypto::generate_salt();
    let db_key = crypto::generate_key(&key, &salt);

    insert_bunker(&Bunker {
        id: Some(1),
        date_created: None,
        date_modified: None,
        deleted: None,
        title: "db_key".to_string(),
        subtitle: None,
        payload: hex::encode(db_key),
    })
    .unwrap();
}

pub fn get_db_key() -> Result<Key<Aes256Gcm>> {
    let conn = Connection::open(DB_PATH)?;
    let mut stmt = conn.prepare("SELECT payload FROM bunker WHERE id = 1")?;
    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        let key_hex: String = row.get(0)?;
        let key_bytes = hex::decode(key_hex).unwrap();
        Ok(*Key::<Aes256Gcm>::from_slice(&key_bytes))
    } else {
        Err(rusqlite::Error::QueryReturnedNoRows)
    }
}

// --- Bunker DB Wrappers ---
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

pub fn is_db_sealed() -> bool {
    let db_bytes = std::fs::read(DB_PATH).unwrap();
    // Check if the database file starts with the expected SQLite header.
    !db_bytes.starts_with(b"SQLite format 3\0")
}

pub fn seal(master_key: &[u8]) {
    if is_db_sealed() {
        println!("Bunker is already sealed.");
        return;
    }

    let salt = crypto::generate_salt();
    let key = crypto::generate_key(master_key, &salt);

    let nonce = crypto::generate_nonce();

    // Read database as bytes and encrypt it.
    let db_bytes = std::fs::read(DB_PATH).unwrap();
    let mut encrypted_db = match crypto::encrypt(&db_bytes, key, &nonce) {
        Ok(data) => data,
        Err(_) => {
            println!("Failed to encrypt bunker. Bunker is not sealed.");
            return;
        }
    };

    // Prepend salt and nonce to the encrypted database for later decryption.
    let mut header = Vec::new();
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);
    encrypted_db.append(&mut header);

    // Write encrypted database back to disk.
    std::fs::write(DB_PATH, encrypted_db).unwrap();
}

pub fn unseal(master_key: &[u8]) {
    if !is_db_sealed() {
        println!("Bunker is not sealed.");
        return;
    }

    let encrypted_db = std::fs::read(DB_PATH).unwrap();

    // Extract salt and nonce from the end of the file.
    let salt = &encrypted_db[encrypted_db.len() - 28..encrypted_db.len() - 12];
    let nonce = &encrypted_db[encrypted_db.len() - 12..];
    let ciphertext = &encrypted_db[..encrypted_db.len() - 28];

    let key = crypto::generate_key(master_key, salt);

    let decrypted_db = match crypto::decrypt(nonce, ciphertext, key) {
        Ok(data) => data,
        Err(_) => {
            println!("Failed to decrypt bunker. Incorrect master key?");
            return;
        }
    };

    // Write decrypted database back to disk.
    std::fs::write(DB_PATH, decrypted_db).unwrap();
}
