//! `otpauth://` URIs, alone or in a list: the format every authenticator shares.

use super::{google_authenticator, Candidate, Import};
use crate::percent;

const SCHEMES: [&str; 2] = ["otpauth://", "otpauth-migration://"];

/// Add every account behind the otpauth URIs that `text` holds.
pub(super) fn read_all(text: &str, import: &mut Import) {
    for uri in split(text) {
        if has_scheme(uri, "otpauth-migration://") {
            google_authenticator::read(uri, import);
        } else {
            read(uri, import);
        }
    }
}

/// Every otpauth URI in `text`, whatever stands between them: a line break, a
/// space, or nothing at all when a terminal swallowed the line breaks.
fn split(text: &str) -> Vec<&str> {
    let starts: Vec<usize> = text
        .char_indices()
        .map(|(at, _)| at)
        .filter(|at| SCHEMES.iter().any(|s| has_scheme(&text[*at..], s)))
        .collect();
    let ends = starts.iter().skip(1).copied().chain([text.len()]);
    starts
        .iter()
        .zip(ends)
        .filter_map(|(start, end)| text[*start..end].lines().next())
        .map(|uri| uri.trim().trim_end_matches([',', ';', '"']))
        .collect()
}

fn has_scheme(text: &str, scheme: &str) -> bool {
    text.get(..scheme.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
}

/// `otpauth://TYPE/LABEL?secret=…&issuer=…`, where LABEL is `issuer:account` or
/// just `account`.
fn read(uri: &str, import: &mut Import) {
    let rest = &uri["otpauth://".len()..];
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let (kind, label) = path.split_once('/').unwrap_or((path, ""));
    let label = percent::decode(label);
    let (label_issuer, account) = match label.split_once(':') {
        Some((issuer, account)) => (Some(issuer.to_string()), account.to_string()),
        None => (None, label),
    };

    let mut kind = kind.to_string();
    let mut candidate = Candidate {
        account: Some(account),
        ..Candidate::default()
    };
    for (key, value) in query.split('&').filter_map(|p| p.split_once('=')) {
        let value = percent::decode_query(value);
        match key.to_ascii_lowercase().as_str() {
            "secret" => candidate.secret = Some(value),
            "issuer" => candidate.issuer = Some(value),
            "algorithm" => candidate.algorithm = Some(value),
            "digits" => candidate.digits = Some(value),
            "period" => candidate.period = Some(value),
            // KeePassXC and Bitwarden mark Steam Guard this way.
            "encoder" => kind = value,
            _ => {}
        }
    }
    candidate.issuer = candidate
        .issuer
        .filter(|issuer| !issuer.trim().is_empty())
        .or(label_issuer);
    import.add(&kind, candidate);
}
