use super::{candidate::text, Candidate, Import};
use serde_json::Value;

/// tofa's own JSON export: one object per vault entry, named `issuer:account`.
pub(super) fn read(entries: &[Value], import: &mut Import) {
    for e in entries {
        let name = e["name"].as_str().unwrap_or("");
        let (issuer, account) = match name.split_once(':') {
            Some((issuer, account)) => (Some(issuer.to_string()), account),
            None => (None, name),
        };
        import.add(
            "TOTP",
            Candidate {
                issuer,
                account: Some(account.to_string()),
                secret: text(&e["secret"]),
                algorithm: text(&e["algorithm"]),
                digits: text(&e["digits"]),
                period: text(&e["period"]),
            },
        );
    }
}
