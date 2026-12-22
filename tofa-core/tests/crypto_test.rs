use tofa_core::crypto::{decrypt, encrypt, CryptoError, Format};

#[test]
fn roundtrip_encrypt_decrypt() {
    let passphrase = "correct horse battery staple";
    let plaintext = b"hello world secret";

    let ciphertext = encrypt(Format::Versioned, passphrase, plaintext).unwrap();
    let (decrypted, _) = decrypt(passphrase, &ciphertext).unwrap();

    assert_eq!(*decrypted, plaintext);
}

#[test]
fn wrong_passphrase_fails() {
    let ciphertext = encrypt(Format::Versioned, "right", b"data").unwrap();
    let result = decrypt("wrong", &ciphertext);
    assert!(result.is_err());
}

#[test]
fn ciphertext_is_not_plaintext() {
    let plaintext = b"supersecret";
    let ciphertext = encrypt(Format::Versioned, "pass", plaintext).unwrap();
    assert!(!ciphertext.windows(plaintext.len()).any(|w| w == plaintext));
}

#[test]
fn two_encryptions_produce_different_ciphertext() {
    let ciphertext1 = encrypt(Format::Versioned, "pass", b"data").unwrap();
    let ciphertext2 = encrypt(Format::Versioned, "pass", b"data").unwrap();
    assert_ne!(ciphertext1, ciphertext2); // different random salt+nonce
}

#[test]
fn a_file_says_how_its_key_was_derived() {
    let blob = encrypt(Format::Versioned, "pass", b"data").unwrap();
    let (header, cost) = (&blob[..8], &blob[8..20]);
    assert_eq!(header, b"TOFAVLT\x02");
    assert_eq!(cost, [0, 0, 1, 0, 3, 0, 0, 0, 1, 0, 0, 0]); // 65536 KiB, 3 passes, 1 lane
}

#[test]
fn the_cost_is_read_from_the_file() {
    let mut blob = encrypt(Format::Versioned, "pass", b"data").unwrap();
    blob[12] = 1; // one pass instead of three: another key
    assert!(matches!(decrypt("pass", &blob), Err(CryptoError::Decrypt)));
}

#[test]
fn a_file_cannot_ask_for_all_the_memory() {
    let mut blob = encrypt(Format::Versioned, "pass", b"data").unwrap();
    let just_over_one_gib: u32 = 1024 * 1024 + 1;
    blob[8..12].copy_from_slice(&just_over_one_gib.to_le_bytes());
    assert!(matches!(
        decrypt("pass", &blob),
        Err(CryptoError::InvalidFormat)
    ));
}

#[test]
fn a_file_from_the_future_asks_for_an_update() {
    let mut blob = encrypt(Format::Versioned, "pass", b"data").unwrap();
    blob[7] = 3;
    assert!(matches!(
        decrypt("pass", &blob),
        Err(CryptoError::TooRecent)
    ));
}

#[test]
fn a_file_cut_short_is_not_a_vault() {
    let blob = encrypt(Format::Versioned, "pass", b"").unwrap();
    assert!(matches!(
        decrypt("pass", &blob[..blob.len() - 1]),
        Err(CryptoError::InvalidFormat)
    ));
}
