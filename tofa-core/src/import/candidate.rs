use crate::qr::{OtpMeta, OtpSecret};
use crate::{secret, totp};
use serde_json::Value;

/// An account as its source describes it. Nothing in it has been checked yet.
#[derive(Default)]
pub(crate) struct Candidate {
    pub issuer: Option<String>,
    pub account: Option<String>,
    pub secret: Option<String>,
    pub algorithm: Option<String>,
    pub digits: Option<String>,
    pub period: Option<String>,
}

impl Candidate {
    /// The account, ready to be stored, or why tofa cannot use it.
    pub fn check(self) -> Result<OtpSecret, String> {
        let raw = self
            .secret
            .filter(|s| !s.trim().is_empty())
            .ok_or("it has no secret")?;
        let secret = secret::normalize(&raw).ok_or("its secret is not valid Base32")?;
        let given = |field: Option<String>| field.filter(|f| !f.trim().is_empty());
        Ok(OtpSecret {
            secret,
            meta: OtpMeta {
                issuer: self.issuer.and_then(|s| printable(&s)),
                account: self.account.and_then(|s| printable(&s)),
                algorithm: given(self.algorithm).map(algorithm).transpose()?,
                digits: given(self.digits).map(digits).transpose()?,
                period: given(self.period).map(period).transpose()?,
            },
        })
    }

    /// What to call the account when it has to be left out.
    pub fn label(&self) -> String {
        let text = |field: &Option<String>| field.as_deref().and_then(printable);
        match (text(&self.issuer), text(&self.account)) {
            (Some(issuer), Some(account)) => format!("{issuer}:{account}"),
            (Some(name), None) | (None, Some(name)) => name,
            (None, None) => "unnamed account".to_string(),
        }
    }
}

/// Names come from QR codes and files anyone can craft, and end up in a
/// terminal: control characters would let them move the cursor or worse.
fn printable(text: &str) -> Option<String> {
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn algorithm(raw: String) -> Result<String, String> {
    totp::canonical_algorithm(&raw)
        .map(String::from)
        .ok_or_else(|| format!("the {raw} algorithm is not supported"))
}

fn digits(raw: String) -> Result<u8, String> {
    raw.trim()
        .parse()
        .ok()
        .filter(|digits| totp::DIGITS.contains(digits))
        .ok_or_else(|| format!("codes of {raw} digits are not supported"))
}

fn period(raw: String) -> Result<u32, String> {
    raw.trim()
        .parse()
        .ok()
        .filter(|period| totp::PERIODS.contains(period))
        .ok_or_else(|| format!("codes that last {raw} seconds are not supported"))
}

/// A field as text, whether the export wrote `6` or `"6"`.
pub(crate) fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}
