use hmac::{Hmac, Mac};
use rand::Rng;
use rand::rngs::OsRng;
use sha2::Sha256;
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::error::SecurityError;

type HmacSha256 = Hmac<Sha256>;

pub fn generate_otp_code() -> String {
    let value: u32 = OsRng.gen_range(0..1_000_000);
    format!("{value:06}")
}

pub fn hash_otp_code(
    challenge_id: Uuid,
    code: &str,
    secret: &str,
) -> Result<String, SecurityError> {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|err| SecurityError::OtpHmac(err.to_string()))?;
    mac.update(challenge_id.as_bytes());
    mac.update(b":");
    mac.update(code.as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

pub fn verify_otp_code(
    challenge_id: Uuid,
    code: &str,
    expected_hash: &str,
    secret: &str,
) -> Result<bool, SecurityError> {
    let computed_hex = hash_otp_code(challenge_id, code, secret)?;
    let computed = match hex::decode(&computed_hex) {
        Ok(bytes) => bytes,
        Err(_) => return Ok(false),
    };
    let expected = match hex::decode(expected_hash) {
        Ok(bytes) => bytes,
        Err(_) => return Ok(false),
    };

    if computed.len() != expected.len() {
        return Ok(false);
    }

    Ok(bool::from(computed.ct_eq(&expected)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_six_digit_zero_padded_code() {
        for _ in 0..25 {
            let code = generate_otp_code();
            assert_eq!(code.len(), 6);
            assert!(code.bytes().all(|b| b.is_ascii_digit()));
        }
    }

    #[test]
    fn hashes_and_verifies_otp_roundtrip() {
        let challenge_id = Uuid::new_v4();
        let secret = "test-otp-secret";
        let hash = hash_otp_code(challenge_id, "042918", secret).expect("hash otp");

        assert_eq!(hash.len(), 64);
        assert!(verify_otp_code(challenge_id, "042918", &hash, secret).expect("verify otp"));
    }

    #[test]
    fn rejects_wrong_code_and_different_challenge_id() {
        let challenge_id = Uuid::new_v4();
        let other_id = Uuid::new_v4();
        let secret = "test-otp-secret";
        let hash = hash_otp_code(challenge_id, "123456", secret).expect("hash otp");

        assert!(
            !verify_otp_code(challenge_id, "654321", &hash, secret).expect("verify wrong code")
        );
        assert!(!verify_otp_code(other_id, "123456", &hash, secret).expect("verify wrong id"));
        assert!(
            !verify_otp_code(challenge_id, "123456", &hash, "different-secret")
                .expect("verify wrong secret")
        );
    }

    #[test]
    fn returns_false_on_malformed_expected_hex() {
        let challenge_id = Uuid::new_v4();
        assert!(
            !verify_otp_code(challenge_id, "123456", "not-valid-hex!", "secret")
                .expect("verify bad hex returns false")
        );
        assert!(
            !verify_otp_code(challenge_id, "123456", "abcd", "secret")
                .expect("verify short hex returns false")
        );
    }
}
