//! `otpauth-migration://` URIs: what Google Authenticator's "Export accounts"
//! QR codes hold. The payload is a protobuf message, read here by hand.

use super::{Candidate, Import};
use crate::percent;
use base64::{
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD},
    Engine as _,
};
use data_encoding::BASE32_NOPAD;

const UNREADABLE: &str = "it could not be decoded";

pub(super) fn read(uri: &str, import: &mut Import) {
    let label = "Google Authenticator export";
    let Some(payload) = payload(uri) else {
        return import.skip(label, UNREADABLE);
    };
    let mut accounts = Vec::new();
    let complete = each_field(&payload, |field| {
        if let Field::Bytes(1, message) = field {
            accounts.push(message.to_vec());
        }
    });
    if complete.is_none() || accounts.is_empty() {
        import.skip(label, UNREADABLE);
    }
    for account in accounts {
        read_account(&account, import);
    }
}

fn payload(uri: &str) -> Option<Vec<u8>> {
    let (_, query) = uri.split_once('?')?;
    let data = query.split('&').find_map(|p| p.strip_prefix("data="))?;
    let data = percent::decode(data);
    [STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD]
        .iter()
        .find_map(|alphabet| alphabet.decode(data.trim()).ok())
}

fn read_account(message: &[u8], import: &mut Import) {
    let mut kind = "TOTP".to_string();
    let mut name = None;
    let mut candidate = Candidate::default();
    let complete = each_field(message, |field| match field {
        Field::Bytes(1, key) => candidate.secret = Some(BASE32_NOPAD.encode(key)),
        Field::Bytes(2, text) => name = Some(String::from_utf8_lossy(text).into_owned()),
        Field::Bytes(3, text) => {
            candidate.issuer = Some(String::from_utf8_lossy(text).into_owned());
        }
        Field::Number(4, algorithm) => candidate.algorithm = Some(algorithm_name(algorithm)),
        Field::Number(5, digits) => {
            candidate.digits = Some(if digits == 2 { "8" } else { "6" }.to_string());
        }
        Field::Number(6, 1) => kind = "HOTP".to_string(),
        _ => {}
    });

    // The name is either `account` or `issuer:account`, whatever field 3 says.
    if let Some(name) = name {
        let issuer = candidate.issuer.take().filter(|i| !i.trim().is_empty());
        (candidate.issuer, candidate.account) = match (issuer, name.split_once(':')) {
            (Some(issuer), _) => {
                let account = name.strip_prefix(&format!("{issuer}:")).unwrap_or(&name);
                (Some(issuer), Some(account.to_string()))
            }
            (None, Some((issuer, account))) => {
                (Some(issuer.to_string()), Some(account.to_string()))
            }
            (None, None) => (None, Some(name)),
        };
    }
    match complete {
        Some(()) => import.add(&kind, candidate),
        None => import.skip(candidate.label(), UNREADABLE),
    }
}

fn algorithm_name(id: u64) -> String {
    match id {
        0 | 1 => "SHA1".to_string(),
        2 => "SHA256".to_string(),
        3 => "SHA512".to_string(),
        4 => "MD5".to_string(),
        other => format!("number {other}"),
    }
}

enum Field<'a> {
    Number(u64, u64),
    Bytes(u64, &'a [u8]),
}

/// Call `visit` on each field of a protobuf message. `None` when it is cut
/// short or malformed.
fn each_field<'a>(message: &'a [u8], mut visit: impl FnMut(Field<'a>)) -> Option<()> {
    let mut rest = message;
    while !rest.is_empty() {
        let tag = varint(&mut rest)?;
        match tag & 7 {
            0 => visit(Field::Number(tag >> 3, varint(&mut rest)?)),
            1 => drop(take(&mut rest, 8)?),
            2 => {
                let length = usize::try_from(varint(&mut rest)?).ok()?;
                visit(Field::Bytes(tag >> 3, take(&mut rest, length)?));
            }
            5 => drop(take(&mut rest, 4)?),
            _ => return None,
        }
    }
    Some(())
}

fn varint(rest: &mut &[u8]) -> Option<u64> {
    let mut value = 0;
    for shift in (0..64).step_by(7) {
        let byte = take(rest, 1)?[0];
        value |= u64::from(byte & 0x7F) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

fn take<'a>(rest: &mut &'a [u8], length: usize) -> Option<&'a [u8]> {
    let (head, tail) = rest.split_at_checked(length)?;
    *rest = tail;
    Some(head)
}
