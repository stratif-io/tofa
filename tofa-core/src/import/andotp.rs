use super::{candidate::text, Candidate, Import};
use serde_json::Value;

pub(super) fn read(entries: &[Value], import: &mut Import) {
    for e in entries {
        import.add(
            e["type"].as_str().unwrap_or(""),
            Candidate {
                issuer: text(&e["issuer"]),
                account: text(&e["label"]),
                secret: text(&e["secret"]),
                algorithm: text(&e["algorithm"]),
                digits: text(&e["digits"]),
                period: text(&e["period"]),
            },
        );
    }
}
