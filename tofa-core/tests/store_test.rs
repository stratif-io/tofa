use tempfile::tempdir;
use tofa_core::crypto::{decrypt, encrypt, Format};
use tofa_core::import::parse_text;
use tofa_core::store::{StoreError, Vault, VaultEntry};

fn make_entry(name: &str) -> VaultEntry {
    // Per-name secret so multi-entry vault tests don't have duplicate secrets
    // that could mask account-collision bugs.
    let secret = match name {
        "GitHub" => "STORETESTGITHUBA",
        "AWS" => "STORETESTAWSAAAA",
        _ => "STORETESTOTHERAA",
    };
    VaultEntry::new(
        name.to_string(),
        secret.to_string(),
        "2026-01-01".to_string(),
    )
}

#[test]
fn save_and_load_roundtrip() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault.enc");
    let passphrase = "correct horse battery staple";

    let mut vault = Vault::new();
    vault.add_entry(make_entry("GitHub"));
    vault.save(&path, passphrase).unwrap();

    let loaded = Vault::load(&path, passphrase).unwrap();
    assert_eq!(loaded.entries().len(), 1);
    assert_eq!(loaded.entries()[0].name, "GitHub");
    assert_eq!(loaded.entries()[0].secret, "STORETESTGITHUBA");
}

#[test]
fn wrong_passphrase_on_load_returns_error() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault.enc");

    let mut vault = Vault::new();
    vault.add_entry(make_entry("GitHub"));
    vault.save(&path, "correct").unwrap();

    assert!(Vault::load(&path, "wrong").is_err());
}

#[test]
fn add_and_remove_entry() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault.enc");

    let mut vault = Vault::new();
    vault.add_entry(make_entry("GitHub"));
    vault.add_entry(make_entry("AWS"));
    vault.save(&path, "pass").unwrap();

    let mut loaded = Vault::load(&path, "pass").unwrap();
    assert_eq!(loaded.entries().len(), 2);

    loaded.remove_entry(0);
    loaded.save(&path, "pass").unwrap();

    let reloaded = Vault::load(&path, "pass").unwrap();
    assert_eq!(reloaded.entries().len(), 1);
    assert_eq!(reloaded.entries()[0].name, "AWS");
}

#[test]
fn empty_vault_saves_and_loads() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault.enc");

    let vault = Vault::new();
    vault.save(&path, "pass").unwrap();

    let loaded = Vault::load(&path, "pass").unwrap();
    assert!(loaded.entries().is_empty());
}

#[test]
fn add_entry_if_unique_returns_true_when_inserted() {
    let mut vault = Vault::new();
    let entry = VaultEntry::new(
        "GitHub:carlo".to_string(),
        "DEDUPTESTAAAAAAA".to_string(),
        "2026-05-07".to_string(),
    );
    let inserted = vault.add_entry_if_unique(entry);
    assert!(inserted, "first insertion should succeed");
    assert_eq!(vault.entries().len(), 1);
}

#[test]
fn add_entry_if_unique_skips_when_name_and_secret_match() {
    // Same (name, secret) is the dedup key — two identical imports of
    // the same QR shouldn't pile up in the vault.
    let mut vault = Vault::new();
    let entry = VaultEntry::new(
        "GitHub:carlo".to_string(),
        "DEDUPTESTAAAAAAA".to_string(),
        "2026-05-07".to_string(),
    );
    assert!(vault.add_entry_if_unique(entry.clone()));
    let inserted_again = vault.add_entry_if_unique(entry);
    assert!(
        !inserted_again,
        "second insertion should be reported as a dup"
    );
    assert_eq!(vault.entries().len(), 1);
}

#[test]
fn add_entry_if_unique_keeps_same_name_with_different_secret() {
    // Two entries can share a name when the secret differs — the user
    // rotated the OTP and wants to keep the old one until they've
    // verified the new one works. (This is also why the dedup key is
    // both fields, not name alone.)
    let mut vault = Vault::new();
    assert!(vault.add_entry_if_unique(VaultEntry::new(
        "GitHub:carlo".to_string(),
        "OLDSECRETAAAAAAA".to_string(),
        "2026-05-07".to_string(),
    )));
    assert!(vault.add_entry_if_unique(VaultEntry::new(
        "GitHub:carlo".to_string(),
        "NEWSECRETAAAAAAA".to_string(),
        "2026-05-07".to_string(),
    )));
    assert_eq!(vault.entries().len(), 2);
}

#[test]
fn add_entry_if_unique_keeps_same_secret_under_different_names() {
    // Same secret under two labels — the user filed the same OTP under
    // both "GitHub" and "Work / GitHub" intentionally. Don't merge.
    let mut vault = Vault::new();
    let secret = "SHAREDSECRETAAAA".to_string();
    assert!(vault.add_entry_if_unique(VaultEntry::new(
        "GitHub:carlo".to_string(),
        secret.clone(),
        "2026-05-07".to_string(),
    )));
    assert!(vault.add_entry_if_unique(VaultEntry::new(
        "Work/GitHub".to_string(),
        secret,
        "2026-05-07".to_string(),
    )));
    assert_eq!(vault.entries().len(), 2);
}

/// Two accounts, passphrase "correct horse", written by the 0.12.2 release.
fn vault_from_0_12_2(dir: &std::path::Path) -> std::path::PathBuf {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/vault/written-by-0.12.2.enc");
    let path = dir.join("vault.enc");
    std::fs::copy(fixture, &path).unwrap();
    path
}

/// A vault file holding exactly this JSON.
fn vault_holding(dir: &std::path::Path, json: &str) -> std::path::PathBuf {
    let path = dir.join("vault.enc");
    let blob = encrypt(Format::Versioned, "pass", json.as_bytes()).unwrap();
    std::fs::write(&path, blob).unwrap();
    path
}

#[test]
fn a_vault_written_by_an_older_release_opens() {
    let dir = tempdir().unwrap();
    let vault = Vault::load(&vault_from_0_12_2(dir.path()), "correct horse").unwrap();
    let names: Vec<_> = vault.entries().iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["GitHub:alice", "Bank:alice"]);
}

#[test]
fn entries_written_before_ids_existed_get_distinct_ids() {
    let dir = tempdir().unwrap();
    let path = vault_holding(
        dir.path(),
        r#"{"version":1,"entries":[
            {"name":"Same","secret":"FIRSTAAAAAAAAAAA","created_at":"2025-01-01"},
            {"name":"Same","secret":"SECONDAAAAAAAAAA","created_at":"2025-01-01"}]}"#,
    );
    let vault = Vault::load(&path, "pass").unwrap();
    let id = vault.entries()[1].id.clone();
    assert_eq!(vault.entry_by_id(&id).unwrap().secret, "SECONDAAAAAAAAAA");
}

#[test]
fn a_vault_from_a_newer_tofa_is_refused_rather_than_stripped() {
    let dir = tempdir().unwrap();
    let path = vault_holding(
        dir.path(),
        r#"{"version":2,"entries":[],"folders":["Work"]}"#,
    );
    assert!(Vault::load(&path, "pass").is_err());
}

#[test]
fn changes_made_at_the_same_time_are_all_kept() {
    let dir = tempdir().unwrap();
    let path = &dir.path().join("vault.enc");
    Vault::create(path, "pass").unwrap();
    let add = |name: &str| {
        let entry = make_entry(name);
        let add = |vault: &mut Vault| {
            vault.add_entry(entry);
            Ok::<_, StoreError>(())
        };
        Vault::update(path, "pass", add).unwrap();
    };
    std::thread::scope(|scope| {
        for name in ["GitHub", "AWS", "Bank", "Mail"] {
            scope.spawn(move || add(name));
        }
    });
    assert_eq!(Vault::load(path, "pass").unwrap().entries().len(), 4);
}

#[test]
fn a_change_that_fails_writes_nothing() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault.enc");
    Vault::create(&path, "pass").unwrap();
    let failed = Vault::update(&path, "pass", |vault| {
        vault.add_entry(make_entry("GitHub"));
        Err::<(), _>("changed my mind".to_string())
    });
    assert_eq!(failed.unwrap_err(), "changed my mind");
    assert!(Vault::load(&path, "pass").unwrap().entries().is_empty());
}

#[test]
fn a_new_vault_never_replaces_an_existing_one() {
    let dir = tempdir().unwrap();
    let path = vault_from_0_12_2(dir.path());
    let error = Vault::create(&path, "correct horse").unwrap_err();
    assert!(matches!(error, StoreError::AlreadyExists(_)));
}

#[test]
fn a_new_vault_needs_a_passphrase() {
    let dir = tempdir().unwrap();
    let error = Vault::create(&dir.path().join("vault.enc"), " ").unwrap_err();
    assert!(matches!(error, StoreError::EmptyPassphrase));
}

#[test]
fn a_passphrase_cannot_be_changed_for_none() {
    let dir = tempdir().unwrap();
    let error = Vault::rekey(&vault_from_0_12_2(dir.path()), "correct horse", "").unwrap_err();
    assert!(matches!(error, StoreError::EmptyPassphrase));
}

#[test]
fn an_older_vault_stays_readable_by_the_tofa_that_wrote_it() {
    let dir = tempdir().unwrap();
    let path = vault_from_0_12_2(dir.path());
    let add = |vault: &mut Vault| {
        vault.add_entry(make_entry("AWS"));
        Ok::<_, StoreError>(())
    };
    Vault::update(&path, "correct horse", add).unwrap();
    let (_, format) = decrypt("correct horse", &std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(format, Format::Bare);
}

#[test]
fn a_new_passphrase_moves_the_vault_to_the_latest_format() {
    let dir = tempdir().unwrap();
    let path = vault_from_0_12_2(dir.path());
    Vault::rekey(&path, "correct horse", "battery staple").unwrap();
    let (_, format) = decrypt("battery staple", &std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(format, Format::Versioned);
    assert!(Vault::load(&path, "correct horse").is_err());
}

#[test]
fn a_missing_vault_is_not_a_wrong_passphrase() {
    let dir = tempdir().unwrap();
    let error = Vault::load(&dir.path().join("vault.enc"), "pass").unwrap_err();
    assert!(!error.is_wrong_passphrase());
}

#[test]
fn a_secret_written_in_groups_is_still_the_same_secret() {
    let mut vault = Vault::new();
    let entry = |secret: &str| VaultEntry::new("Same".into(), secret.into(), String::new());
    vault.add_entry(entry("jbsw y3dp"));
    assert!(!vault.add_entry_if_unique(entry("JBSWY3DP")));
}

#[test]
fn entries_are_dated_the_way_they_always_were() {
    let today = tofa_core::today_iso();
    let shape = today.replace(|c: char| c.is_ascii_digit(), "9");
    assert_eq!(shape, "9999-99-99", "{today}");
}

#[test]
fn an_import_says_what_became_of_each_account() {
    let mut vault = Vault::new();
    vault.import(
        parse_text("otpauth://totp/Old:a?secret=OLDAAAAAAAAAAAAA").unwrap(),
        None,
    );
    let paste = "otpauth://totp/Old:a?secret=OLDAAAAAAAAAAAAA
        otpauth://totp/New:a?secret=NEWAAAAAAAAAAAAA
        otpauth://hotp/Bank:a?secret=BANKAAAAAAAAAAAA";
    let report = vault.import(parse_text(paste).unwrap(), None);
    assert_eq!(
        report.to_string(),
        "Imported 1 account(s). Skipped 1 duplicate(s). \
         Left out 1: Bank:a (counter-based codes are not supported)."
    );
}

#[test]
fn a_chosen_name_applies_to_a_single_account() {
    let mut vault = Vault::new();
    let one = parse_text("otpauth://totp/Old:a?secret=OLDAAAAAAAAAAAAA").unwrap();
    assert_eq!(vault.import(one, Some("Mine")).added, ["Mine"]);
}

#[test]
fn a_chosen_name_never_applies_to_several_accounts() {
    let mut vault = Vault::new();
    let two = "otpauth://totp/A?secret=AAAAAAAAAAAAAAAA otpauth://totp/B?secret=BBBBBBBBBBBBBBBB";
    let report = vault.import(parse_text(two).unwrap(), Some("Mine"));
    assert_eq!(report.added, ["A", "B"]);
}

#[cfg(unix)]
mod on_disk {
    use super::*;
    use std::io::Read;
    use std::os::unix::fs::{symlink, PermissionsExt};

    fn mode(path: &std::path::Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn a_vault_and_its_folder_belong_to_their_owner_only() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tofa/vault.enc");
        Vault::new().save(&path, "pass").unwrap();
        assert_eq!((mode(&path), mode(path.parent().unwrap())), (0o600, 0o700));
    }

    #[test]
    fn a_vault_kept_behind_a_link_stays_there() {
        let dir = tempdir().unwrap();
        let (link, synced) = (dir.path().join("vault.enc"), dir.path().join("synced.enc"));
        Vault::new().save(&synced, "pass").unwrap();
        symlink(&synced, &link).unwrap();

        let mut vault = Vault::load(&link, "pass").unwrap();
        vault.add_entry(make_entry("GitHub"));
        vault.save(&link, "pass").unwrap();

        assert!(link.is_symlink());
        assert_eq!(Vault::load(&synced, "pass").unwrap().entries().len(), 1);
    }

    #[test]
    fn destroying_a_vault_behind_a_link_destroys_the_vault() {
        let dir = tempdir().unwrap();
        let (link, synced) = (dir.path().join("vault.enc"), dir.path().join("synced.enc"));
        Vault::create(&synced, "pass").unwrap();
        symlink(&synced, &link).unwrap();
        Vault::destroy(&link).unwrap();
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    /// A named pipe, open at both ends: each would wait for the other.
    fn named_pipe(path: &std::path::Path) -> std::fs::File {
        let made = std::process::Command::new("mkfifo").arg(path).status();
        assert!(made.unwrap().success());
        let mut both_ways = std::fs::File::options();
        both_ways.read(true).write(true).open(path).unwrap()
    }

    /// On macOS a pipe refuses locks with the same error as some network drives.
    #[test]
    fn a_vault_can_be_changed_where_there_are_no_locks() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("vault.enc");
        let _pipe = named_pipe(&dir.path().join("vault.enc.lock"));
        Vault::create(&path, "passphrase").unwrap();
        let add = |vault: &mut Vault| {
            vault.add_entry(make_entry("GitHub"));
            Ok::<_, StoreError>(())
        };
        let (vault, ()) = Vault::update(&path, "passphrase", add).unwrap();
        assert_eq!(vault.entries()[0].name, "GitHub");
    }

    #[test]
    fn a_named_pipe_is_written_to_rather_than_replaced() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("pipe");
        let mut pipe = named_pipe(&path);
        tofa_core::write_private(&path, b"secret").unwrap();
        assert!(!path.is_file(), "replaced by a file");
        let mut received = [0; 6];
        pipe.read_exact(&mut received).unwrap();
        assert_eq!(&received, b"secret");
    }

    #[test]
    fn a_private_file_that_cannot_be_written_leaves_nothing_behind() {
        let dir = tempdir().unwrap();
        let folder = dir.path().join("export.json");
        std::fs::create_dir(&folder).unwrap();
        assert!(tofa_core::write_private(&folder, b"secret").is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_file_that_was_open_to_all_is_closed_when_replaced() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("export.json");
        std::fs::write(&path, "old").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        tofa_core::write_private(&path, b"new").unwrap();
        assert_eq!(mode(&path), 0o600);
    }
}
