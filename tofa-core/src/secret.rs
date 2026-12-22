//! Base32 secrets, in the many shapes people and other apps write them.

use data_encoding::{Encoding, BASE32_NOPAD};
use std::sync::LazyLock;
use zeroize::Zeroizing;

/// Base32 that forgives leftover bits: some services hand out secrets whose
/// last letter carries more bits than the key needs.
static LENIENT_BASE32: LazyLock<Encoding> = LazyLock::new(|| {
    let mut spec = BASE32_NOPAD.specification();
    spec.check_trailing_bits = false;
    spec.encoding().expect("a valid Base32 specification")
});

/// The one form tofa stores: upper case, without spaces, dashes or padding.
/// `None` when `raw` is not Base32.
///
/// ```
/// use tofa_core::secret::normalize;
/// assert_eq!(normalize("jbsw y3dp-ehpk 3pxp===="), Some("JBSWY3DPEHPK3PXP".to_string()));
/// assert_eq!(normalize("not base32 !!"), None);
/// ```
#[must_use]
pub fn normalize(raw: &str) -> Option<String> {
    let secret: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect::<String>()
        .trim_end_matches('=')
        .to_ascii_uppercase();
    decode_normalized(&secret).map(|_| secret)
}

/// The key bytes behind a secret, or `None` when it is not Base32.
#[must_use]
pub fn decode(raw: &str) -> Option<Zeroizing<Vec<u8>>> {
    decode_normalized(&Zeroizing::new(normalize(raw)?))
}

fn decode_normalized(secret: &str) -> Option<Zeroizing<Vec<u8>>> {
    if !secret
        .bytes()
        .all(|b| matches!(b, b'A'..=b'Z' | b'2'..=b'7'))
    {
        return None;
    }
    // A length of 1, 3 or 6 letters past a full block ends on a letter that
    // adds no whole byte. Other authenticators ignore it, and so do we.
    let dangling = usize::from(matches!(secret.len() % 8, 1 | 3 | 6));
    let key = LENIENT_BASE32
        .decode(&secret.as_bytes()[..secret.len() - dangling])
        .ok()?;
    (!key.is_empty()).then(|| Zeroizing::new(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_with_leftover_bits_still_decodes() {
        assert_eq!(decode("MZ").as_deref(), Some(&b"f".to_vec()));
    }

    #[test]
    fn a_letter_too_many_is_ignored() {
        assert_eq!(decode("JBSWY3DPA"), decode("JBSWY3DP"));
    }

    #[test]
    fn a_letter_too_many_still_has_to_be_a_letter() {
        assert_eq!(normalize("JBSWY3DP&"), None);
    }

    #[test]
    fn nothing_is_not_a_secret() {
        assert_eq!(normalize(" -= "), None);
    }
}
