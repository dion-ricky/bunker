use crate::crypto;
use rusqlite::Connection;

const DB_PATH: &str = "db/data.db";

pub fn init(){
    let conn = Connection::open(DB_PATH).unwrap();
    // Run init.sql to set up the database.
    conn.execute_batch(include_str!("../db/init.sql")).unwrap();
}

fn is_db_sealed() -> bool {
    let db_bytes = std::fs::read(DB_PATH).unwrap();
    // Check if the database file starts with the expected SQLite header.
    !db_bytes.starts_with(b"SQLite format 3\0")
}

pub fn seal(master_key: &[u8]) {
    if is_db_sealed() {
        println!("Database is already sealed.");
        return;
    }

    let salt = crypto::generate_salt();
    let key = crypto::generate_key(master_key, &salt);

    let nonce = crypto::generate_nonce();

    // Read database as bytes and encrypt it.
    let db_bytes = std::fs::read(DB_PATH).unwrap();
    let mut encrypted_db = crypto::encrypt(&db_bytes, key, &nonce);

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
        println!("Database is not sealed.");
        return;
    }

    let encrypted_db = std::fs::read(DB_PATH).unwrap();

    // Extract salt and nonce from the end of the file.
    let salt = &encrypted_db[encrypted_db.len() - 28..encrypted_db.len() - 12];
    let nonce = &encrypted_db[encrypted_db.len() - 12..];
    let ciphertext = &encrypted_db[..encrypted_db.len() - 28];

    let key = crypto::generate_key(master_key, salt);

    let decrypted_db = crypto::decrypt(nonce, ciphertext, key);

    // Write decrypted database back to disk.
    std::fs::write(DB_PATH, decrypted_db).unwrap();
}
