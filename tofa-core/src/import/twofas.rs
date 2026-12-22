use super::{candidate::text, Candidate, Import};
use serde_json::Value;

/// A 2FAS backup: a `services` array, with the code's settings under `otp`.
pub(super) fn read(services: &[Value], import: &mut Import) {
    for service in services {
        let otp = &service["otp"];
        import.add(
            otp["tokenType"].as_str().unwrap_or(""),
            Candidate {
                issuer: text(&otp["issuer"]).or_else(|| text(&service["name"])),
                account: text(&otp["account"]).or_else(|| text(&otp["label"])),
                secret: text(&service["secret"]),
                algorithm: text(&otp["algorithm"]),
                digits: text(&otp["digits"]),
                period: text(&otp["period"]),
            },
        );
    }
}
