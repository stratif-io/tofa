use super::{otpauth, Candidate, Import};

/// A KeePassXC CSV export:
/// `Group,Title,Username,Password,URL,Notes,TOTP,Icon,Modified Time,Created`.
/// The `TOTP` column holds an `otpauth://` URI or a bare secret.
pub(super) fn read(csv: &str, import: &mut Import) -> Result<(), String> {
    let mut records = records(csv).into_iter();
    let header = records.next().ok_or("KeePassXC CSV: empty file")?;
    let column = |name: &str| header.iter().position(|c| c.eq_ignore_ascii_case(name));
    let totp = column("TOTP").ok_or("KeePassXC CSV: no 'TOTP' column in header")?;
    let title = column("Title").unwrap_or(1);

    for record in records {
        let field = |at: usize| record.get(at).cloned().unwrap_or_default();
        if field(totp).starts_with("otpauth://") {
            otpauth::read_all(&field(totp), import);
        } else if !field(totp).trim().is_empty() {
            import.add(
                "TOTP",
                Candidate {
                    issuer: Some(field(title)),
                    secret: Some(field(totp)),
                    ..Candidate::default()
                },
            );
        }
    }
    Ok(())
}

/// RFC 4180: a quoted field may hold commas, line breaks and `""` for a quote,
/// so records cannot be told apart by looking at lines.
fn records(csv: &str) -> Vec<Vec<String>> {
    let mut records = vec![vec![String::new()]];
    let mut quoted = false;
    let mut chars = csv.chars().peekable();
    while let Some(c) = chars.next() {
        let record = records.last_mut().expect("there is always a record");
        let field = record.last_mut().expect("there is always a field");
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if field.is_empty() => quoted = true,
            ',' if !quoted => record.push(String::new()),
            '\n' if !quoted => records.push(vec![String::new()]),
            '\r' if !quoted => {}
            _ => field.push(c),
        }
    }
    records.retain(|record| record.iter().any(|field| !field.is_empty()));
    records
}
