use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE: &str = "learning_space_session";
pub const SESSION_TTL_SECS: i64 = 60 * 60 * 24 * 30;

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex(&hasher.finalize())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// `expected_hash` is the SHA-256 hex digest of the configured password.
/// The plaintext password is never stored.
pub fn verify_password(password: &str, expected_hash: &str) -> bool {
    constant_time_eq(&sha256_hex(password), &expected_hash.to_lowercase())
}

fn sign(secret: &str, message: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");
    mac.update(message.as_bytes());
    hex(&mac.finalize().into_bytes())
}

/// Stateless session token: "<expiry-unix-seconds>.<hmac>".
pub fn issue_session_token(secret: &str, now_unix: i64) -> String {
    let exp = now_unix + SESSION_TTL_SECS;
    format!("{exp}.{}", sign(secret, &exp.to_string()))
}

pub fn verify_session_token(secret: &str, token: &str, now_unix: i64) -> bool {
    let Some((exp_str, sig)) = token.split_once('.') else {
        return false;
    };
    let Ok(exp) = exp_str.parse::<i64>() else {
        return false;
    };
    if exp <= now_unix {
        return false;
    }
    constant_time_eq(&sign(secret, exp_str), sig)
}

pub fn cookie_value(headers: &axum::http::HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        let part = part.trim();
        if let Some((k, v)) = part.split_once('=') {
            if k.trim() == name {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_verification() {
        let hash = sha256_hex("correct horse");
        assert!(verify_password("correct horse", &hash));
        assert!(!verify_password("wrong", &hash));
    }

    #[test]
    fn session_token_roundtrip_and_expiry() {
        let token = issue_session_token("secret", 1_000);
        assert!(verify_session_token("secret", &token, 2_000));
        assert!(!verify_session_token("other", &token, 2_000));
        assert!(!verify_session_token("secret", &token, 1_000 + SESSION_TTL_SECS + 1));
        assert!(!verify_session_token("secret", "garbage", 2_000));
    }
}
