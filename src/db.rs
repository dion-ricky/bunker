use rusqlite::Connection;

pub fn init(){
    let conn = Connection::open("db/database.db").unwrap();
    // Run init.sql to set up the database.
    conn.execute_batch(include_str!("../db/init.sql")).unwrap();
}