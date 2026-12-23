use laravel::cookie::Cookie;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

pub const GUEST_COOKIE_NAME: &str = "toeic_guest";

pub fn hash_guest_token(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    let bytes = hasher.finalize();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn guest_hash_from_request(request: &Request) -> Option<String> {
    request
        .cookie(GUEST_COOKIE_NAME)
        .filter(|s| !s.is_empty())
        .map(|raw| hash_guest_token(&raw))
}

pub fn ensure_guest_identity(request: &Request) -> (String, Option<Cookie>) {
    if let Some(raw) = request.cookie(GUEST_COOKIE_NAME).filter(|s| !s.is_empty()) {
        return (hash_guest_token(&raw), None);
    }

    let raw = laravel::str::random(40);
    let hashed = hash_guest_token(&raw);
    let cookie = Cookie::new(GUEST_COOKIE_NAME, raw).max_age(30.days());

    (hashed, Some(cookie))
}
