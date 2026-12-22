use super::{candidate::text, otpauth, Candidate, Import};
use serde_json::Value;

/// Bitwarden keeps the code of a login in `login.totp`, either as an
/// `otpauth://` URI or as a bare secret named after its item.
pub(super) fn read(items: &[Value], import: &mut Import) {
    for item in items {
        let totp = item["login"]["totp"].as_str().unwrap_or("");
        if totp.is_empty() {
            continue; // a login without a code, a note, a card…
        }
        if totp.starts_with("otpauth://") {
            otpauth::read_all(totp, import);
            continue;
        }
        let (kind, secret) = match totp.strip_prefix("steam://") {
            Some(secret) => ("STEAM", secret),
            None => ("TOTP", totp),
        };
        import.add(
            kind,
            Candidate {
                issuer: text(&item["name"]),
                secret: Some(secret.to_string()),
                ..Candidate::default()
            },
        );
    }
}
