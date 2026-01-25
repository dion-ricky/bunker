use aes_gcm::{
    Aes256Gcm, Key, Nonce, aead::{Aead, AeadCore, KeyInit, OsRng, rand_core::RngCore}
};
use argon2::Argon2;

pub fn encrypt(data: &[u8], key: Key<Aes256Gcm>, nonce: &[u8]) -> Result<Vec<u8>, aes_gcm::aead::Error> {
    let cipher = Aes256Gcm::new(&key);
    let nonce = Nonce::from_slice(nonce);
    cipher.encrypt(nonce, data)
}

pub fn decrypt(nonce: &[u8], ciphertext: &[u8], key: Key<Aes256Gcm>) -> Result<Vec<u8>, aes_gcm::aead::Error> {
    let cipher = Aes256Gcm::new(&key);
    let nonce = Nonce::from_slice(nonce);
    cipher.decrypt(nonce, ciphertext)
}

pub fn generate_random_bytes(len: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; len];
    OsRng.fill_bytes(&mut bytes);
    bytes
}

pub fn generate_key(master_key: &[u8], salt: &[u8]) -> Key<Aes256Gcm> {
    let mut key = [0u8; 32];
    Argon2::default().hash_password_into(master_key, salt, &mut key).unwrap();
    *Key::<Aes256Gcm>::from_slice(&key)
}

pub fn generate_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    salt
}

pub fn generate_nonce() -> [u8; 12] {
    Aes256Gcm::generate_nonce(&mut OsRng).into()
}