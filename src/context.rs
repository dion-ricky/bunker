use std::sync::Mutex;
use aes_gcm::{Aes256Gcm, Key};

pub struct Context {
    pub db_key: Mutex<Option<Key<Aes256Gcm>>>,
}
