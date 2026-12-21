use argon2::Argon2;
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{
    Error as PasswordHashError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};

use crate::error::SecurityError;

pub fn hash_password(password: &str) -> Result<String, SecurityError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|err| SecurityError::PasswordHash(err.to_string()))?;

    Ok(hash.to_string())
}

pub fn verify_password(password: &str, password_hash: &str) -> Result<bool, SecurityError> {
    let parsed_hash = PasswordHash::new(password_hash)
        .map_err(|err| SecurityError::InvalidStoredHash(err.to_string()))?;

    match Argon2::default().verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(true),
        Err(PasswordHashError::Password) => Ok(false),
        Err(err) => Err(SecurityError::PasswordVerify(err.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_password() {
        let hash = hash_password("password123").expect("hash should succeed");
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("password123", &hash).expect("verify should succeed"));
    }

    #[test]
    fn rejects_wrong_password() {
        let hash = hash_password("password123").expect("hash should succeed");
        assert!(!verify_password("wrong-password", &hash).expect("verify should return bool"));
    }

    #[test]
    fn generates_unique_salts_per_hash() {
        let first = hash_password("password123").expect("first hash should succeed");
        let second = hash_password("password123").expect("second hash should succeed");
        assert_ne!(first, second);
        assert!(verify_password("password123", &first).expect("first verify should succeed"));
        assert!(verify_password("password123", &second).expect("second verify should succeed"));
    }
}
