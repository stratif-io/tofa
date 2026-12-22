//! The TUI, driven key by key on a terminal that only exists in memory.

use crossterm::event::{Event, KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{backend::TestBackend, style::Color, Terminal};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime};
use tempfile::TempDir;
use tofa::theme::palette;
use tofa::tui::App;
use tofa_core::{generate_code_now, StoreError, Vault, VaultEntry};

const PASSPHRASE: &str = "testpass";
const LOCK_AFTER: Duration = Duration::from_secs(600);
const ALICE: &str = "otpauth://totp/AWS:alice?secret=TUIALICEAAAAAAAA";
const BOB: &str = "otpauth://totp/Bank:bob?secret=TUIBOBAAAAAAAAAA";
const COUNTER: &str = "otpauth://hotp/Old:carol?secret=TUICAROLAAAAAAAA&counter=1";

struct Tui {
    app: App,
    terminal: Terminal<TestBackend>,
    clipboard: Rc<RefCell<Vec<String>>>,
    folder: TempDir,
}

impl Tui {
    /// The first screen, with no vault yet.
    fn start() -> Self {
        Self::start_in(TempDir::new().unwrap())
    }

    fn start_in(folder: TempDir) -> Self {
        let clipboard = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&clipboard);
        let copy = move |text: &str| {
            copies.borrow_mut().push(text.to_string());
            true
        };
        let path = folder.path().join("vault.enc");
        let mut tui = Self {
            app: App::new(path, Some(LOCK_AFTER), Box::new(copy)),
            terminal: Terminal::new(TestBackend::new(100, 24)).unwrap(),
            clipboard,
            folder,
        };
        tui.settle();
        tui
    }

    /// An open vault with these accounts.
    fn with(names: &[&str]) -> Self {
        Self::with_entries(
            names
                .iter()
                .zip('A'..)
                .map(|(name, letter)| entry(name, letter)),
        )
    }

    fn with_entries(entries: impl IntoIterator<Item = VaultEntry>) -> Self {
        let folder = TempDir::new().unwrap();
        let mut vault = Vault::new();
        entries.into_iter().for_each(|entry| vault.add_entry(entry));
        vault
            .save(&folder.path().join("vault.enc"), PASSPHRASE)
            .unwrap();
        let mut tui = Self::start_in(folder);
        tui.write(PASSPHRASE);
        tui.press(KeyCode::Enter);
        tui
    }

    /// What the event loop does between two events.
    fn settle(&mut self) {
        while {
            self.terminal.draw(|frame| self.app.draw(frame)).unwrap();
            self.app.work()
        } {}
    }

    fn send(&mut self, event: Event) {
        self.app.on_event(event);
        self.settle();
    }

    fn press(&mut self, key: KeyCode) {
        self.send(Event::Key(key.into()));
    }

    fn write(&mut self, text: &str) {
        text.chars().for_each(|c| self.press(KeyCode::Char(c)));
    }

    fn paste(&mut self, text: &str) {
        self.send(Event::Paste(text.to_string()));
    }

    fn click(&mut self, column: u16, row: u16) {
        self.send(Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }));
    }

    /// Let this much time go by.
    fn wait(&mut self, time: Duration) {
        self.app.tick(SystemTime::now() + time);
        self.settle();
    }

    fn screen(&self) -> String {
        self.terminal.backend().to_string()
    }

    fn line(&self, row: usize) -> String {
        self.screen().lines().nth(row).unwrap().to_string()
    }

    fn vault_path(&self) -> PathBuf {
        self.folder.path().join("vault.enc")
    }

    /// The names in the vault file.
    fn saved(&self) -> Vec<String> {
        let vault = Vault::load(&self.vault_path(), PASSPHRASE).unwrap();
        vault.entries().iter().map(|e| e.name.clone()).collect()
    }

    /// What the desktop app or the CLI does while the TUI is open.
    fn add_from_elsewhere(&self, name: &str) {
        let add = |vault: &mut Vault| {
            vault.add_entry(entry(name, 'Z'));
            Ok::<_, StoreError>(())
        };
        Vault::update(&self.vault_path(), PASSPHRASE, add).unwrap();
    }
}

/// An account whose code stays the same for the whole test.
fn entry(name: &str, letter: char) -> VaultEntry {
    let secret = format!("TUIACCOUNTAAAAA{letter}");
    let mut entry = VaultEntry::new(name.to_string(), secret, "2026-01-01".to_string());
    entry.period = 86_400;
    entry
}

#[test]
fn deleting_an_account_keeps_what_another_tofa_just_added() {
    let mut tui = Tui::with(&["AWS", "GitHub"]);
    tui.add_from_elsewhere("Bank");
    tui.write("dy");
    assert_eq!(tui.saved(), ["GitHub", "Bank"]);
}

#[test]
fn an_account_added_elsewhere_shows_up() {
    let mut tui = Tui::with(&["AWS"]);
    tui.add_from_elsewhere("Bank");
    tui.wait(Duration::from_secs(2));
    assert!(tui.screen().contains("Bank"), "{}", tui.screen());
}

#[test]
fn a_passphrase_changed_elsewhere_locks_the_vault() {
    let mut tui = Tui::with(&["AWS"]);
    Vault::rekey(&tui.vault_path(), PASSPHRASE, "another").unwrap();
    tui.wait(Duration::from_secs(2));
    assert!(!tui.screen().contains("AWS"), "{}", tui.screen());
}

#[test]
fn a_click_copies_the_code_of_the_account_under_it() {
    let names: Vec<String> = (0..26).map(|n| format!("Account{n:02}")).collect();
    let mut tui = Tui::with(&names.iter().map(String::as_str).collect::<Vec<_>>());
    (0..25).for_each(|_| tui.press(KeyCode::Down));
    let first_row = tui.line(2);
    assert!(first_row.contains("Account16"), "{}", tui.screen());
    tui.click(5, 2);
    let account16 = entry("Account16", 'Q');
    let code = generate_code_now(&account16).unwrap();
    assert_eq!(*tui.clipboard.borrow(), [code]);
}

#[test]
fn a_click_on_the_help_line_copies_nothing() {
    let names: Vec<String> = (0..26).map(|n| format!("Account{n:02}")).collect();
    let mut tui = Tui::with(&names.iter().map(String::as_str).collect::<Vec<_>>());
    tui.click(5, 22);
    assert_eq!(*tui.clipboard.borrow(), [""; 0]);
}

#[test]
fn a_vault_left_alone_locks_itself() {
    let mut tui = Tui::with(&["AWS"]);
    tui.wait(LOCK_AFTER + Duration::from_secs(1));
    assert!(!tui.screen().contains("AWS"), "{}", tui.screen());
}

#[test]
fn a_passphrase_can_be_pasted() {
    let folder = Tui::with(&["AWS"]).folder;
    let mut tui = Tui::start_in(folder);
    tui.paste("testpass\n");
    tui.press(KeyCode::Enter);
    assert!(tui.screen().contains("AWS"), "{}", tui.screen());
}

#[test]
fn uris_pasted_on_the_list_are_imported() {
    let mut tui = Tui::with(&["GitHub"]);
    tui.paste(&format!("{ALICE}\n{BOB}"));
    assert_eq!(tui.saved(), ["GitHub", "AWS:alice", "Bank:bob"]);
}

#[test]
fn a_file_dropped_on_the_terminal_is_imported() {
    let mut tui = Tui::with(&["GitHub"]);
    let file = tui.folder.path().join("my codes.txt");
    std::fs::write(&file, ALICE).unwrap();
    let as_pasted = file.display().to_string().replace(' ', "\\ ");
    tui.paste(&as_pasted);
    assert_eq!(tui.saved(), ["GitHub", "AWS:alice"]);
}

#[test]
fn an_import_shows_what_it_leaves_out() {
    let mut tui = Tui::with(&["GitHub"]);
    tui.paste(&format!("{ALICE}\n{COUNTER}"));
    assert!(tui.screen().contains("Old:carol"), "{}", tui.screen());
}

#[test]
fn a_slash_searches_the_accounts() {
    let mut tui = Tui::with(&["AWS", "GitHub", "Bank"]);
    tui.write("/git");
    let screen = tui.screen();
    assert!(
        screen.contains("GitHub") && !screen.contains("AWS"),
        "{screen}"
    );
}

#[test]
fn an_account_found_by_searching_is_the_one_copied() {
    let mut tui = Tui::with(&["AWS", "GitHub", "Bank"]);
    tui.write("/ban");
    tui.press(KeyCode::Enter);
    tui.write("y");
    let code = generate_code_now(&entry("Bank", 'C')).unwrap();
    assert_eq!(*tui.clipboard.borrow(), [code]);
}

#[test]
fn an_account_found_by_searching_is_the_one_deleted() {
    let mut tui = Tui::with(&["AWS", "GitHub", "Bank"]);
    tui.write("/ban");
    tui.press(KeyCode::Enter);
    tui.write("dy");
    assert_eq!(tui.saved(), ["AWS", "GitHub"]);
}

#[test]
fn a_damaged_account_does_not_close_the_tui() {
    let mut broken = entry("Broken", 'A');
    broken.period = 0;
    let tui = Tui::with_entries([broken]);
    assert!(tui.screen().contains("Broken"), "{}", tui.screen());
}

#[test]
fn a_vault_in_use_stays_open() {
    let mut tui = Tui::with(&["AWS"]);
    tui.wait(LOCK_AFTER - Duration::from_secs(5));
    assert!(tui.screen().contains("AWS"), "{}", tui.screen());
}

#[test]
fn a_secret_shows_only_once_the_passphrase_is_typed_again() {
    let mut tui = Tui::with(&["AWS"]);
    tui.write(" s");
    let before = tui.screen();
    tui.write(PASSPHRASE);
    tui.press(KeyCode::Enter);
    let after = tui.screen();
    assert!(!before.contains("TUIACCOUNT"), "{before}");
    assert!(after.contains("TUIACCOUNT"), "{after}");
}

#[test]
fn a_wrong_passphrase_shows_no_secret() {
    let mut tui = Tui::with(&["AWS"]);
    tui.write(" swrong");
    tui.press(KeyCode::Enter);
    let screen = tui.screen();
    assert!(!screen.contains("TUIACCOUNT"), "{screen}");
}

#[test]
fn an_export_holds_every_account_whatever_the_search() {
    let mut tui = Tui::with(&["AWS", "GitHub"]);
    tui.write("/git");
    tui.press(KeyCode::Enter);
    tui.write("euy");
    let copied = tui.clipboard.borrow().concat();
    assert!(
        copied.contains("AWS") && copied.contains("GitHub"),
        "{copied}"
    );
}

#[test]
fn an_account_deleted_elsewhere_closes_its_details() {
    let mut tui = Tui::with(&["AWS", "GitHub"]);
    tui.write(" ");
    let delete = |vault: &mut Vault| {
        vault.remove_entry(0);
        Ok::<_, StoreError>(())
    };
    Vault::update(&tui.vault_path(), PASSPHRASE, delete).unwrap();
    tui.wait(Duration::from_secs(2));
    assert!(tui.line(2).contains("› GitHub"), "{}", tui.screen());
}

#[test]
fn a_new_account_gets_its_name_confirmed() {
    let mut tui = Tui::with(&["GitHub"]);
    tui.paste(ALICE);
    tui.write(" (work)");
    tui.press(KeyCode::Enter);
    assert_eq!(tui.saved(), ["GitHub", "AWS:alice (work)"]);
}

#[test]
fn a_secret_typed_on_its_own_is_given_a_name() {
    let mut tui = Tui::with(&["GitHub"]);
    tui.write("ajbsw y3dp ehpk 3pxp");
    tui.press(KeyCode::Enter);
    tui.write("Bank");
    tui.press(KeyCode::Enter);
    assert_eq!(tui.saved(), ["GitHub", "Bank"]);
}

#[test]
fn naming_an_account_says_how_to_save_it() {
    let mut tui = Tui::with(&["GitHub"]);
    tui.paste(ALICE);
    assert!(tui.screen().contains("[ Enter ] save"), "{}", tui.screen());
}

#[test]
fn a_file_typed_in_the_form_is_imported() {
    let mut tui = Tui::with(&["GitHub"]);
    let file = tui.folder.path().join("codes.txt");
    std::fs::write(&file, ALICE).unwrap();
    tui.write(&format!("a{}", file.display()));
    tui.press(KeyCode::Enter);
    assert_eq!(tui.saved(), ["GitHub", "AWS:alice"]);
}

#[test]
fn a_change_that_cannot_be_saved_is_said_so() {
    let mut tui = Tui::with(&["AWS", "GitHub"]);
    std::fs::remove_file(tui.vault_path()).unwrap();
    tui.write("dy");
    let screen = tui.screen();
    assert!(screen.contains("Nothing was saved"), "{screen}");
}

#[test]
fn a_damaged_vault_is_not_blamed_on_the_passphrase() {
    let folder = TempDir::new().unwrap();
    std::fs::write(folder.path().join("vault.enc"), "damaged").unwrap();
    let mut tui = Tui::start_in(folder);
    tui.write(PASSPHRASE);
    tui.press(KeyCode::Enter);
    let screen = tui.screen();
    assert!(!screen.contains("Wrong passphrase"), "{screen}");
}

#[test]
fn an_empty_passphrase_creates_no_vault() {
    let mut tui = Tui::start();
    tui.write("  ");
    tui.press(KeyCode::Enter);
    tui.write("  ");
    tui.press(KeyCode::Enter);
    assert!(!tui.vault_path().exists());
}

#[test]
fn a_new_vault_is_there_as_soon_as_its_passphrase_is_chosen() {
    let mut tui = Tui::start();
    tui.write(PASSPHRASE);
    tui.press(KeyCode::Enter);
    tui.write(PASSPHRASE);
    tui.press(KeyCode::Enter);
    assert!(tui.vault_path().exists());
}

#[test]
fn good_news_is_not_shown_as_an_error() {
    let mut tui = Tui::with(&["GitHub", "AWS"]);
    tui.write("dy");
    let buffer = tui.terminal.backend().buffer();
    let red = |cell: &&ratatui::buffer::Cell| cell.fg == palette::DANGER;
    assert_eq!(
        buffer.content.iter().filter(red).count(),
        0,
        "{}",
        tui.screen()
    );
    assert_ne!(palette::DANGER, Color::Reset);
}

#[test]
fn too_many_accounts_for_one_qr_code_is_said_so() {
    let accounts = (0..100).map(|n| {
        let mut account = entry(&format!("Company{n}:someone"), 'A');
        account.period = 30;
        account
    });
    let mut tui = Tui::with_entries(accounts);
    tui.write("e");
    tui.press(KeyCode::Enter);
    assert!(tui.screen().contains("do not fit"), "{}", tui.screen());
}
