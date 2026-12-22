use super::{candidate::text, Candidate, Import};
use serde_json::Value;

/// Raivo calls the period `timer`, and writes its numbers as strings.
pub(super) fn read(entries: &[Value], import: &mut Import) {
    for e in entries {
        import.add(
            e["kind"].as_str().unwrap_or(""),
            Candidate {
                issuer: text(&e["issuer"]),
                account: text(&e["account"]),
                secret: text(&e["secret"]),
                algorithm: text(&e["algorithm"]),
                digits: text(&e["digits"]),
                period: text(&e["timer"]),
            },
        );
    }
}
