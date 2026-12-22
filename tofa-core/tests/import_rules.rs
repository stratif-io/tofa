//! What an import may never do: lose an account without a word, or store one
//! that shows wrong codes.

use std::io::Write;
use tofa_core::import::{
    parse_bytes, parse_csv, parse_files, parse_input, parse_json_bytes, parse_qr_contents,
    parse_text, Import,
};

const GOOD: &[u8] = b"otpauth://totp/Good:alice?secret=GOODAAAAAAAAAAAA";

fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, content) in files {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(*name, options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// `name secret` for each account, so that a test reads in one line.
fn listed(import: &Import) -> Vec<String> {
    import
        .accounts
        .iter()
        .map(|a| format!("{} {}", a.meta.derive_name(), a.secret))
        .collect()
}

/// `label (reason)` for each account that was left out.
fn left_out(import: &Import) -> Vec<String> {
    import.skipped.iter().map(ToString::to_string).collect()
}

#[test]
fn accents_survive_percent_encoding() {
    let uri =
        "otpauth://totp/Soci%C3%A9t%C3%A9%20G%C3%A9n%C3%A9rale:zo%C3%A9?secret=ACCENTSAAAAAAAAA";
    let import = parse_input(uri).unwrap();
    assert_eq!(
        import.accounts[0].meta.derive_name(),
        "Société Générale:zoé"
    );
}

#[test]
fn a_plus_in_an_address_stays_a_plus() {
    let uri = "otpauth://totp/Mail:alice+work@example.com?secret=PLUSADDRESSAAAAA";
    let import = parse_input(uri).unwrap();
    assert_eq!(
        import.accounts[0].meta.derive_name(),
        "Mail:alice+work@example.com"
    );
}

#[test]
fn a_stray_percent_sign_loses_no_text() {
    let uri = "otpauth://totp/100%zz:alice?secret=STRAYPERCENTAAAA";
    let import = parse_input(uri).unwrap();
    assert_eq!(import.accounts[0].meta.derive_name(), "100%zz:alice");
}

#[test]
fn control_characters_never_reach_a_name() {
    let uri = "otpauth://totp/Evil%1B%5B2J:al%0Aice?secret=CONTROLCHARSAAAA";
    let import = parse_input(uri).unwrap();
    assert_eq!(import.accounts[0].meta.derive_name(), "Evil[2J:alice");
}

#[test]
fn a_counter_based_uri_is_refused_with_the_reason() {
    let error = parse_input("otpauth://hotp/Bank:alice?secret=COUNTERBASEDAAAA&counter=1");
    assert_eq!(
        error.unwrap_err(),
        "Nothing could be imported: Bank:alice (counter-based codes are not supported)."
    );
}

#[test]
fn accounts_left_out_are_named_with_the_reason() {
    let aegis = br#"{"db":{"entries":[
        {"type":"totp","name":"alice","issuer":"Good","info":{"secret":"GOODAAAAAAAAAAAA"}},
        {"type":"hotp","name":"alice","issuer":"Bank","info":{"secret":"BANKAAAAAAAAAAAA"}},
        {"type":"steam","name":"alice","issuer":"Steam","info":{"secret":"STEAMAAAAAAAAAAA"}},
        {"type":"totp","name":"alice","issuer":"Empty","info":{"secret":""}},
        {"type":"totp","name":"alice","issuer":"Old","info":{"secret":"MDFIVEAAAAAAAAAA","algo":"MD5"}}]}}"#;
    assert_eq!(
        left_out(&parse_json_bytes(aegis).unwrap()),
        [
            "Bank:alice (counter-based codes are not supported)",
            "Steam:alice (Steam Guard codes are not supported)",
            "Empty:alice (it has no secret)",
            "Old:alice (the MD5 algorithm is not supported)",
        ]
    );
}

#[test]
fn a_steam_secret_kept_by_a_password_manager_is_left_out() {
    let json = br#"{"items":[
        {"type":1,"name":"Steam","login":{"totp":"steam://STEAMAAAAAAAAAAA"}},
        {"type":1,"name":"Good","login":{"totp":"GOODAAAAAAAAAAAA"}}]}"#;
    assert_eq!(
        left_out(&parse_json_bytes(json).unwrap()),
        ["Steam (Steam Guard codes are not supported)"]
    );
}

#[test]
fn qr_codes_about_something_else_are_none_of_our_business() {
    let contents = [
        "WIFI:S:Home;T:WPA;P:secret;;".to_string(),
        "HELLO".to_string(),
        "otpauth://totp/Good:alice?secret=GOODAAAAAAAAAAAA".to_string(),
    ];
    let import = parse_qr_contents(&contents).unwrap();
    assert_eq!(listed(&import), ["Good:alice GOODAAAAAAAAAAAA"]);
    assert_eq!(left_out(&import), Vec::<String>::new());
}

#[test]
fn an_unreadable_file_of_an_archive_is_named() {
    let archive = zip_of(&[
        ("codes/good.txt", GOOD),
        ("codes/broken.json", b"{"),
        ("print.html", b""),
        ("__MACOSX/codes/._good.txt", b""),
    ]);
    let import = parse_bytes("codes.zip", &archive).unwrap();
    assert_eq!(listed(&import), ["Good:alice GOODAAAAAAAAAAAA"]);
    assert_eq!(import.skipped[0].label, "codes/broken.json");
    assert_eq!(import.skipped.len(), 1);
}

#[test]
fn archives_side_by_side_in_an_archive_are_all_read() {
    let inner = zip_of(&[("good.txt", GOOD)]);
    let archive = zip_of(&[("a.zip", &inner), ("b.zip", &inner), ("c.zip", &inner)]);
    let import = parse_bytes("all.zip", &archive).unwrap();
    assert_eq!(import.accounts.len(), 3);
}

#[test]
fn archives_nested_too_deep_are_not_opened() {
    let inner = zip_of(&[("good.txt", GOOD)]);
    let deeper = zip_of(&[("inner.zip", &inner)]);
    let deepest = zip_of(&[("deeper.zip", &deeper)]);
    assert!(parse_bytes("deepest.zip", &deepest).is_err());
}

#[test]
fn a_secret_never_shows_in_debug_output() {
    let import = parse_input("GOODAAAAAAAAAAAA").unwrap();
    assert!(!format!("{import:?}").contains("GOODAAAAAAAAAAAA"));
}

#[test]
fn a_uri_with_a_period_of_zero_is_refused() {
    assert!(parse_input("otpauth://totp/Bad:alice?secret=PERIODZEROAAAAAA&period=0").is_err());
}

#[test]
fn a_uri_with_an_unreadable_digit_count_is_refused() {
    assert!(parse_input("otpauth://totp/Bad:alice?secret=DIGITSBADAAAAAAA&digits=six").is_err());
}

#[test]
fn a_uri_whose_secret_is_not_base32_is_refused() {
    assert!(parse_input("otpauth://totp/Bad:alice?secret=not-base32-!!").is_err());
}

#[test]
fn a_secret_is_stored_in_its_canonical_form() {
    let csv = "Group,Title,Username,Password,URL,Notes,TOTP\nR,Shop,,,,,jbsw y3dp ehpk 3pxp\n";
    let import = parse_csv(csv).unwrap();
    assert_eq!(listed(&import), ["Shop JBSWY3DPEHPK3PXP"]);
}

#[test]
fn a_note_on_several_lines_does_not_hide_the_next_account() {
    let csv = "Group,Title,Username,Password,URL,Notes,TOTP\n\
        R,One,,,,\"first line\nsecond, line\",ONEAAAAAAAAAAAAA\n\
        R,Two,,,,,TWOAAAAAAAAAAAAA\n";
    let import = parse_csv(csv).unwrap();
    assert_eq!(
        listed(&import),
        ["One ONEAAAAAAAAAAAAA", "Two TWOAAAAAAAAAAAAA"]
    );
}

#[test]
fn a_secret_on_its_own_is_not_a_list_of_uris() {
    let error = parse_text("GOODAAAAAAAAAAAA").unwrap_err();
    assert_eq!(error, "No otpauth:// URI found.");
}

#[test]
fn uris_pasted_without_a_line_break_are_all_read() {
    let paste = "otpauth://totp/GitHub:alice?secret=GLUEDGITHUBAAAAA&issuer=GitHub\
        otpauth://totp/AWS:alice?secret=GLUEDAWSAAAAAAAA&issuer=AWS";
    let import = parse_text(paste).unwrap();
    assert_eq!(
        listed(&import),
        [
            "GitHub:alice GLUEDGITHUBAAAAA",
            "AWS:alice GLUEDAWSAAAAAAAA"
        ]
    );
}

#[test]
fn one_bad_item_does_not_sink_the_others() {
    let json = br#"{"items":[
        {"type":1,"name":"Bad","login":{"totp":"otpauth://totp/Bad?issuer=Bad"}},
        {"type":1,"name":"Good","login":{"totp":"GOODAAAAAAAAAAAA"}}]}"#;
    let import = parse_json_bytes(json).unwrap();
    assert_eq!(listed(&import), ["Good GOODAAAAAAAAAAAA"]);
}

#[test]
fn a_digit_count_is_never_cut_down_to_fit() {
    // 262 used to become 6 once squeezed into a byte.
    let json = br#"[{"name":"Wide:alice","secret":"WIDEDIGITSAAAAAA","digits":262}]"#;
    assert!(parse_json_bytes(json).is_err());
}

#[test]
fn an_algorithm_tofa_cannot_compute_is_refused() {
    let json = br#"[{"name":"Old:alice","secret":"MDFIVEAAAAAAAAAA","algorithm":"MD5"}]"#;
    assert!(parse_json_bytes(json).is_err());
}

#[test]
fn an_encrypted_2fas_backup_says_that_it_is_encrypted() {
    let json = br#"{"services":[],"schemaVersion":4,"servicesEncrypted":"abc:def:ghi"}"#;
    let error = parse_json_bytes(json).unwrap_err();
    assert!(error.contains("encrypted"), "{error}");
}

#[test]
fn an_encrypted_bitwarden_export_says_that_it_is_encrypted() {
    let json = br#"{"encrypted":true,"passwordProtected":true,"data":"2.abc"}"#;
    let error = parse_json_bytes(json).unwrap_err();
    assert!(error.contains("encrypted"), "{error}");
}

#[test]
fn an_archive_that_expands_without_end_is_not_read_to_its_end() {
    let mut huge = vec![b' '; 40 * 1024 * 1024];
    huge.extend_from_slice(GOOD);
    let archive = zip_of(&[("huge.txt", &huge)]);
    assert!(parse_bytes("bomb.zip", &archive).is_err());
}

#[test]
fn a_gif_of_a_qr_code_is_read() {
    let code = qrcode::QrCode::new("otpauth://totp/Gif:alice?secret=GIFPICTUREAAAAAA").unwrap();
    let picture = code
        .render::<image::Luma<u8>>()
        .module_dimensions(8, 8)
        .build();
    let mut gif = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageLuma8(picture)
        .into_rgba8()
        .write_to(&mut gif, image::ImageFormat::Gif)
        .unwrap();
    let import = parse_bytes("code.gif", gif.get_ref()).unwrap();
    assert_eq!(listed(&import), ["Gif:alice GIFPICTUREAAAAAA"]);
}

#[test]
fn a_file_that_cannot_be_read_does_not_sink_the_others() {
    let folder = tempfile::tempdir().unwrap();
    let good = folder.path().join("codes.txt");
    let bad = folder.path().join("notes.docx");
    std::fs::write(&good, "otpauth://totp/AWS:alice?secret=GOODAAAAAAAAAAAA").unwrap();
    std::fs::write(&bad, "hello").unwrap();
    let import = parse_files(&[bad, good]).unwrap();
    assert_eq!(listed(&import), ["AWS:alice GOODAAAAAAAAAAAA"]);
    assert_eq!(
        left_out(&import),
        ["notes.docx (Unsupported file extension: .docx)"]
    );
}

#[test]
fn a_file_chosen_alone_explains_itself() {
    let folder = tempfile::tempdir().unwrap();
    let bad = folder.path().join("notes.docx");
    std::fs::write(&bad, "hello").unwrap();
    let reason = parse_files(&[bad]).unwrap_err();
    assert_eq!(reason, "Unsupported file extension: .docx");
}
