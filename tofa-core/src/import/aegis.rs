use super::{candidate::text, Candidate, Import};
use serde_json::Value;

pub(super) fn read(entries: &[Value], import: &mut Import) {
    for e in entries {
        let info = &e["info"];
        import.add(
            e["type"].as_str().unwrap_or(""),
            Candidate {
                issuer: text(&e["issuer"]),
                account: text(&e["name"]),
                secret: text(&info["secret"]),
                algorithm: text(&info["algo"]),
                digits: text(&info["digits"]),
                period: text(&info["period"]),
            },
        );
    }
}
