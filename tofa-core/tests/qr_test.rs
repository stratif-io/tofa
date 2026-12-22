use tofa_core::import::{parse_file, parse_input};
use tofa_core::qr::{
    build_masked_otpauth_uri, build_otpauth_uri, uri_to_qr_lines, OtpMeta, OtpSecret, QrError,
};
use tofa_core::VaultEntry;

#[test]
fn parse_raw_base32_secret() {
    let result = parse_input("QRTESTRAWSECRETA").unwrap().accounts.remove(0);
    assert_eq!(result.secret, "QRTESTRAWSECRETA");
}

#[test]
fn parse_otpauth_uri() {
    let uri = "otpauth://totp/GitHub?secret=QRTESTOTPAUTHURI&issuer=GitHub";
    let result = parse_input(uri).unwrap().accounts.remove(0);
    assert_eq!(result.secret, "QRTESTOTPAUTHURI");
}

#[test]
fn parse_otpauth_uri_missing_secret_returns_error() {
    let uri = "otpauth://totp/GitHub?issuer=GitHub";
    assert!(parse_input(uri).is_err());
}

#[test]
fn invalid_input_returns_error() {
    assert!(parse_input("!!!notvalid!!!").is_err());
}

#[test]
fn parse_qr_image_file() {
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qr/test_qr.png");

    if fixture.exists() {
        let result = parse_file(&fixture).unwrap().accounts.remove(0);
        assert_eq!(result.secret, "QRTESTUNIQUEAAAA");
    } else {
        eprintln!("Skipping QR image test — fixture not found");
    }
}

#[test]
fn a_masked_uri_shows_16_bullets_whatever_the_length_of_the_secret() {
    let secret = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let entry = VaultEntry::new("Vault:user".into(), secret.into(), String::new());
    assert_eq!(
        build_masked_otpauth_uri(&entry),
        "otpauth://totp/Vault%3Auser?secret=••••••••••••••••&issuer=Vault\
         &algorithm=SHA1&digits=6&period=30"
    );
}

#[test]
fn into_vault_entry_applies_standard_defaults_when_meta_is_empty() {
    // RFC 6238 / Google Authenticator defaults: SHA1 / 6 digits / 30s.
    // Every import path used to spell these out inline (`unwrap_or(30)`,
    // `unwrap_or(6)`, `unwrap_or_else(|| "SHA1".to_string())`) — pin
    // the rule centrally so a future change lands in one place.
    let otp = OtpSecret {
        secret: "DEFAULTTESTAAAAA".to_string(),
        meta: OtpMeta::default(),
    };
    let entry = otp.into_vault_entry("Discord:bob".to_string(), "2026-05-07".to_string());
    assert_eq!(entry.name, "Discord:bob");
    assert_eq!(entry.secret, "DEFAULTTESTAAAAA");
    assert_eq!(entry.created_at, "2026-05-07");
    assert_eq!(entry.algorithm, "SHA1");
    assert_eq!(entry.digits, 6);
    assert_eq!(entry.period, 30);
    assert!(
        entry.id.is_empty(),
        "id is generated on add_entry, not here"
    );
}

#[test]
fn into_vault_entry_preserves_explicit_meta() {
    // 8 digits, 60s period, SHA256 — not common, but the migration
    // protobuf and otpauth URI both can carry them. The conversion
    // must not silently downgrade.
    let otp = OtpSecret {
        secret: "EXPLICITTESTAAAA".to_string(),
        meta: OtpMeta {
            issuer: Some("Vault".to_string()),
            account: Some("admin".to_string()),
            algorithm: Some("SHA256".to_string()),
            digits: Some(8),
            period: Some(60),
        },
    };
    let entry = otp.into_vault_entry("Vault:admin".to_string(), "2026-05-07".to_string());
    assert_eq!(entry.algorithm, "SHA256");
    assert_eq!(entry.digits, 8);
    assert_eq!(entry.period, 60);
}

#[test]
fn a_secret_that_is_also_in_the_name_does_not_show() {
    let entry = VaultEntry::new(
        "Demo:DEMOAAAAAAAAAAAA".into(),
        "DEMOAAAAAAAAAAAA".into(),
        String::new(),
    );
    let shown = build_masked_otpauth_uri(&entry);
    assert!(!shown.contains("secret=DEMO"), "{shown}");
}

#[test]
fn a_secret_stored_in_groups_makes_a_valid_uri() {
    let entry = VaultEntry::new("Old".into(), "demo aaaa-aaaa aaaa".into(), String::new());
    assert!(build_otpauth_uri(&entry).contains("?secret=DEMOAAAAAAAAAAAA&"));
}

#[test]
fn too_many_accounts_for_a_qr_code_is_an_error() {
    let error = uri_to_qr_lines(&"x".repeat(3000)).unwrap_err();
    assert!(matches!(error, QrError::TooMuchData));
}
