use super::{candidate::text, Candidate, Import};
use data_encoding::BASE32_NOPAD;
use serde_json::Value;

/// FreeOTP+ writes each key as an array of signed Java bytes.
pub(super) fn read(tokens: &[Value], import: &mut Import) {
    for t in tokens {
        import.add(
            t["type"].as_str().unwrap_or(""),
            Candidate {
                issuer: text(&t["issuerExt"]).or_else(|| text(&t["issuerInt"])),
                account: text(&t["label"]),
                secret: secret(t),
                algorithm: text(&t["algo"]),
                digits: text(&t["digits"]),
                period: text(&t["period"]),
            },
        );
    }
}

fn secret(token: &Value) -> Option<String> {
    if let Some(encoded) = token["secret_base32"].as_str().filter(|s| !s.is_empty()) {
        return Some(encoded.to_string());
    }
    let key: Option<Vec<u8>> = token["secret"]
        .as_array()?
        .iter()
        .map(|byte| byte.as_i64().map(|b| (b & 0xFF) as u8))
        .collect();
    Some(BASE32_NOPAD.encode(&key?))
}
