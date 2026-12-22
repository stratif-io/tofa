//! What the TUI does with each key, click and passing second. It knows nothing
//! of the terminal itself, so tests can drive it.

use super::screens;
use super::state::{AppState, Job, Screen, Tone};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use ratatui::Frame;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tofa_core::{
    expand_home, generate_code_now, import, qr::build_otpauth_uri, uri_to_qr_lines, Import,
    OpenVault, QrError, SelectionExportError, StoreError, Vault, VaultEntry,
};
use zeroize::Zeroizing;

/// Puts a text in the clipboard, and says whether it could.
pub type Clipboard = Box<dyn FnMut(&str) -> bool>;

pub struct App {
    state: AppState,
    vault: Option<OpenVault>,
    path: PathBuf,
    lock_after: Option<Duration>,
    /// By the clock rather than an `Instant`, which stops while the computer
    /// sleeps.
    last_input: SystemTime,
    clipboard: Clipboard,
    finished: bool,
}

impl App {
    /// `lock_after` is how long the vault stays open when nobody touches it.
    #[must_use]
    pub fn new(path: PathBuf, lock_after: Option<Duration>, clipboard: Clipboard) -> Self {
        let mut app = Self {
            state: AppState::default(),
            vault: None,
            path,
            lock_after,
            last_input: SystemTime::now(),
            clipboard,
            finished: false,
        };
        app.lock();
        app
    }

    /// Whether the user asked to leave.
    #[must_use]
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Whether clicks are ours. They are the terminal's on the screens that show
    /// a text to select.
    #[must_use]
    pub fn wants_mouse(&self) -> bool {
        !matches!(self.state.screen, Screen::Fullscreen | Screen::UriList)
    }

    pub fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        let state = &mut self.state;
        let all = self.vault.as_ref().map_or(&[][..], OpenVault::entries);
        let listed = listed(all, &state.search);
        match state.screen {
            Screen::Unlock => screens::unlock::render(f, area, state, &self.path),
            Screen::List => screens::list::render(f, area, state, &listed, all.len()),
            Screen::Fullscreen => {
                if let Some(entry) = listed.get(state.selected) {
                    screens::fullscreen::render(f, area, state, entry);
                }
            }
            Screen::AddForm => screens::add_form::render(f, area, state),
            Screen::AddName => screens::add_name::render(f, area, state),
            Screen::DeleteConfirm => screens::delete_confirm::render(f, area, state),
            Screen::FilePicker => screens::file_picker::render(f, area, state),
            Screen::Export => {
                screens::list::render(f, area, state, &listed, all.len());
                screens::export::render(f, area, state, all);
            }
            Screen::Qr => screens::qr::render(f, area, state),
            Screen::UriList => screens::export_uri_list::render(f, area, state),
        }
        if let Some(job) = &state.job {
            screens::busy::render(f, area, job.announcement());
        } else if let Some(toast) = &state.toast {
            screens::toast::render(f, area, toast);
        }
    }

    /// Do the slow work that the last drawing announced. Returns whether there
    /// was any, in which case the screen has to be drawn again.
    pub fn work(&mut self) -> bool {
        let Some(job) = self.state.job.take() else {
            return false;
        };
        match job {
            Job::Add => self.add(),
            Job::Delete => self.delete(),
            Job::Import(import) => self.import(Ok(import)),
            Job::ImportFiles(files) => self.import(import::parse_files(&files)),
        }
        true
    }

    /// Time goes by.
    pub fn tick(&mut self, now: SystemTime) {
        let seen = |until: Option<SystemTime>| until.is_some_and(|until| until <= now);
        if self.state.toast.as_ref().is_some_and(|t| seen(t.until)) {
            self.state.toast = None;
        }
        let idle = now.duration_since(self.last_input).unwrap_or_default();
        if self.lock_after.is_some_and(|limit| idle >= limit) && self.vault.is_some() {
            self.lock();
        }
        self.follow_changes();
    }

    pub fn on_event(&mut self, event: Event) {
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Release => return,
            Event::Key(key)
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    && key.code == KeyCode::Char('c') =>
            {
                self.finished = true;
            }
            Event::Key(key) => self.on_key(key.code),
            Event::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left) => {
                self.on_click(mouse.column, mouse.row);
            }
            Event::Paste(text) => self.on_paste(&text),
            _ => return,
        }
        self.last_input = SystemTime::now();
    }

    fn on_key(&mut self, key: KeyCode) {
        self.state.toast = None;
        match self.state.screen {
            Screen::Unlock => self.unlock_key(key),
            Screen::List if self.state.searching => self.search_key(key),
            Screen::List => self.list_key(key),
            Screen::Fullscreen if self.state.revealing => self.reveal_key(key),
            Screen::Fullscreen => self.fullscreen_key(key),
            Screen::AddForm => self.add_form_key(key),
            Screen::AddName => self.add_name_key(key),
            Screen::DeleteConfirm => self.delete_confirm_key(key),
            Screen::FilePicker => self.file_picker_key(key),
            Screen::Export => self.export_key(key),
            Screen::Qr => self.qr_key(key),
            Screen::UriList => self.uri_list_key(key),
        }
    }

    fn on_click(&mut self, column: u16, row: u16) {
        if self.state.toast.take().is_some() {
            return;
        }
        match self.state.screen {
            Screen::List => {
                let count = self.listed().len();
                let account = self.state.account_at(column, row);
                if let Some(index) = account.filter(|index| *index < count) {
                    self.state.selected = index;
                    self.copy_code();
                }
            }
            Screen::Export => self.state.screen = Screen::List,
            _ => {}
        }
    }

    /// Text pasted in a field goes to that field. Anywhere else, it is accounts
    /// to import, or files that were dropped on the terminal.
    fn on_paste(&mut self, text: &str) {
        self.state.toast = None;
        let state = &mut self.state;
        let field: &mut String = match state.screen {
            Screen::Unlock if state.unlock_confirming => &mut state.passphrase_confirm,
            Screen::Unlock => &mut state.passphrase_input,
            Screen::Fullscreen if state.revealing => &mut state.reveal_passphrase,
            Screen::List if state.searching => &mut state.search,
            Screen::AddName => &mut state.add_name,
            Screen::FilePicker => &mut state.fp_query,
            Screen::List => return self.take_in(text),
            Screen::AddForm if dropped_files(text).is_some() => return self.take_in(text),
            Screen::AddForm => &mut state.add_input,
            _ => return,
        };
        field.push_str(text.trim_end_matches(['\r', '\n']));
    }

    // ----- the vault -----

    /// Forget the vault and everything that was on screen or being typed.
    fn lock(&mut self) {
        self.vault = None;
        self.state = AppState {
            is_new_vault: !self.path.exists(),
            codes_hidden: self.state.codes_hidden,
            ..AppState::default()
        };
    }

    fn open(&mut self, vault: OpenVault) {
        self.lock();
        self.state.screen = if vault.entries().is_empty() {
            Screen::AddForm
        } else {
            Screen::List
        };
        self.vault = Some(vault);
    }

    /// Change the vault. Says so and returns `None` when that fails.
    fn change<T>(&mut self, change: impl FnOnce(&mut Vault) -> T) -> Option<T> {
        let vault = self.vault.as_mut()?;
        match vault.change(|vault| Ok::<_, StoreError>(change(vault))) {
            Ok(outcome) => Some(outcome),
            Err(error) => {
                let reason = format!("Nothing was saved: {error}.");
                self.state.tell(Tone::Bad, reason);
                None
            }
        }
    }

    /// Show what the desktop app or another terminal did to the vault. Not in
    /// the middle of something else: the list must not move under the user.
    fn follow_changes(&mut self) {
        if !matches!(self.state.screen, Screen::List | Screen::Fullscreen) {
            return;
        }
        let selected = self.selected().map(|entry| entry.id.clone());
        let Some(vault) = &mut self.vault else { return };
        match vault.refresh() {
            Ok(false) => {}
            Ok(true) => self.select(selected.as_deref()),
            Err(error) if error.is_wrong_passphrase() => {
                self.lock();
                self.state.unlock_error = Some("The passphrase was changed elsewhere.".into());
            }
            Err(error) => {
                let reason = format!("The vault changed and cannot be read: {error}.");
                self.state.tell(Tone::Bad, reason);
            }
        }
    }

    /// The accounts on the list.
    fn listed(&self) -> Vec<&VaultEntry> {
        listed(self.entries(), &self.state.search)
    }

    fn entries(&self) -> &[VaultEntry] {
        self.vault.as_ref().map_or(&[], OpenVault::entries)
    }

    fn selected(&self) -> Option<&VaultEntry> {
        self.listed().get(self.state.selected).copied()
    }

    /// Select this account, or its neighbour if it is gone.
    fn select(&mut self, id: Option<&str>) {
        let listed = self.listed();
        let rank = listed.iter().position(|entry| Some(&*entry.id) == id);
        let last = listed.len().saturating_sub(1);
        if rank.is_none() && self.state.screen == Screen::Fullscreen {
            self.state.screen = Screen::List;
        }
        self.state.selected = rank.unwrap_or(self.state.selected.min(last));
    }

    /// Show the whole list, on this account.
    fn show(&mut self, id: Option<&str>) {
        self.state.search.clear();
        self.state.screen = Screen::List;
        self.select(id);
    }

    // ----- slow work -----

    fn add(&mut self) {
        let Some(account) = self.state.adding.clone() else {
            return;
        };
        let name = self.state.add_name.trim().to_string();
        let import = Import {
            accounts: vec![account],
            skipped: Vec::new(),
        };
        let added = self.change(|vault| {
            let report = vault.import(import, Some(&name));
            let id = vault.entries().last().map(|entry| entry.id.clone());
            id.filter(|_| !report.added.is_empty())
        });
        match added {
            Some(Some(id)) => {
                self.state.clear_add_form();
                self.show(Some(&id));
                self.state.say(format!("Added: {name}"));
            }
            Some(None) => {
                self.state.form_error = Some(format!("\"{name}\" is already in the vault."));
            }
            None => {}
        }
    }

    fn delete(&mut self) {
        let Some((id, _)) = self.state.deleting.take() else {
            return;
        };
        self.state.screen = Screen::List;
        if self.change(|vault| vault.remove_by_id(&id)).is_none() {
            return;
        }
        self.select(None);
        if self.entries().is_empty() {
            self.state.clear_add_form();
            self.state.screen = Screen::AddForm;
        } else {
            self.state.say("Deleted.");
        }
    }

    fn import(&mut self, import: Result<Import, String>) {
        self.state.clear_add_form();
        self.state.screen = Screen::List;
        let import = match import {
            Ok(import) => import,
            Err(reason) => {
                return self
                    .state
                    .tell(Tone::Bad, format!("Import failed: {reason}"))
            }
        };
        if let Some(report) = self.change(|vault| vault.import(import, None)) {
            let tone = if report.skipped.is_empty() {
                Tone::Good
            } else {
                Tone::Mixed
            };
            self.state.tell(tone, report.to_string());
        }
    }

    // ----- unlocking -----

    fn unlock_key(&mut self, key: KeyCode) {
        let state = &mut self.state;
        let field = if state.unlock_confirming {
            &mut state.passphrase_confirm
        } else {
            &mut state.passphrase_input
        };
        match key {
            KeyCode::Char(c) => field.push(c),
            KeyCode::Backspace => {
                field.pop();
            }
            KeyCode::Tab => {
                (self.clipboard)(&self.path.to_string_lossy());
            }
            KeyCode::Esc if state.unlock_confirming => {
                state.unlock_confirming = false;
                state.passphrase_confirm = Zeroizing::default();
                state.unlock_error = None;
            }
            KeyCode::Enter => self.submit_passphrase(),
            _ => {}
        }
    }

    fn submit_passphrase(&mut self) {
        let state = &mut self.state;
        state.unlock_error = None;
        if state.is_new_vault && !state.unlock_confirming {
            if state.passphrase_input.trim().is_empty() {
                state.unlock_error = Some("The passphrase cannot be empty.".to_string());
            } else {
                state.unlock_confirming = true;
            }
            return;
        }
        if state.is_new_vault && state.passphrase_input != state.passphrase_confirm {
            state.unlock_error = Some("Passphrases do not match.".to_string());
            state.passphrase_confirm = Zeroizing::default();
            return;
        }
        let passphrase = std::mem::take(&mut state.passphrase_input);
        let opened = if state.is_new_vault {
            OpenVault::create(self.path.clone(), passphrase)
        } else {
            OpenVault::open(self.path.clone(), passphrase)
        };
        match opened {
            Ok(vault) => self.open(vault),
            Err(error) => {
                self.lock();
                self.state.unlock_error = Some(if error.is_wrong_passphrase() {
                    "Wrong passphrase.".to_string()
                } else {
                    format!("Error: {error}.")
                });
            }
        }
    }

    // ----- the list and one account -----

    fn list_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') => self.finished = true,
            KeyCode::Esc => {
                let selected = self.selected().map(|entry| entry.id.clone());
                self.show(selected.as_deref());
            }
            KeyCode::Up | KeyCode::Char('k') => self.go(-1),
            KeyCode::Down | KeyCode::Char('j') => self.go(1),
            KeyCode::Char('/') => {
                self.state.search.clear();
                self.state.searching = true;
            }
            KeyCode::Char(' ' | 'i') if self.selected().is_some() => {
                self.state.hide_secret();
                self.state.screen = Screen::Fullscreen;
            }
            KeyCode::Char('a') => {
                self.state.clear_add_form();
                self.state.screen = Screen::AddForm;
            }
            KeyCode::Char('d') => {
                if let Some(entry) = self.selected() {
                    self.state.deleting = Some((entry.id.clone(), entry.name.clone()));
                    self.state.screen = Screen::DeleteConfirm;
                }
            }
            KeyCode::Char('h') => self.state.codes_hidden = !self.state.codes_hidden,
            KeyCode::Char('e') => self.choose_exported(),
            KeyCode::Char('y') => self.copy_code(),
            KeyCode::Char('u') => self.copy_uri(),
            KeyCode::Char('l') => self.lock(),
            _ => {}
        }
    }

    fn search_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up => self.go(-1),
            KeyCode::Down => self.go(1),
            KeyCode::Enter => self.state.searching = false,
            KeyCode::Esc => {
                self.state.searching = false;
                let selected = self.selected().map(|entry| entry.id.clone());
                self.show(selected.as_deref());
            }
            KeyCode::Char(c) => {
                self.state.search.push(c);
                self.state.selected = 0;
            }
            KeyCode::Backspace => {
                self.state.search.pop();
                self.state.selected = 0;
            }
            _ => {}
        }
    }

    /// Select the previous or the next account.
    fn go(&mut self, step: isize) {
        let last = self.listed().len().saturating_sub(1);
        let selected = self.state.selected.saturating_add_signed(step).min(last);
        if selected != self.state.selected {
            self.state.hide_secret();
        }
        self.state.selected = selected;
    }

    fn fullscreen_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc | KeyCode::Char('q' | ' ' | 'i') => {
                self.state.hide_secret();
                self.state.screen = Screen::List;
            }
            KeyCode::Up | KeyCode::Char('k') => self.go(-1),
            KeyCode::Down | KeyCode::Char('j') => self.go(1),
            KeyCode::Char('y') => self.copy_code(),
            KeyCode::Char('u') => self.copy_uri(),
            KeyCode::Char('r') => {
                if let Some(entry) = self.selected() {
                    let title = "Scan with your authenticator app".to_string();
                    self.show_qrs(vec![(title, build_otpauth_uri(entry))], Screen::Fullscreen);
                }
            }
            KeyCode::Char('l') => self.lock(),
            KeyCode::Char('s') if self.state.secret_visible => self.state.hide_secret(),
            KeyCode::Char('s') => self.state.revealing = true,
            _ => {}
        }
    }

    fn reveal_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc => self.state.hide_secret(),
            KeyCode::Char(c) => self.state.reveal_passphrase.push(c),
            KeyCode::Backspace => {
                self.state.reveal_passphrase.pop();
            }
            KeyCode::Enter => {
                let typed = std::mem::take(&mut self.state.reveal_passphrase);
                if self.vault.as_ref().is_some_and(|v| v.opens_with(&typed)) {
                    self.state.revealing = false;
                    self.state.secret_visible = true;
                } else {
                    self.state.tell(Tone::Bad, "Wrong passphrase.");
                }
            }
            _ => {}
        }
    }

    fn copy_code(&mut self) {
        match self.selected().map(generate_code_now) {
            Some(Ok(code)) => self.copy(&code, "Copied to clipboard".to_string()),
            Some(Err(error)) => self.state.tell(Tone::Bad, format!("No code: {error}.")),
            None => {}
        }
    }

    /// Useful for migrating an account to another authenticator without
    /// exporting the whole vault.
    fn copy_uri(&mut self) {
        if let Some(uri) = self.selected().map(build_otpauth_uri) {
            self.copy(&uri, "URI copied to clipboard".to_string());
        }
    }

    fn copy(&mut self, text: &str, success: String) {
        if (self.clipboard)(text) {
            self.state.say(success);
        } else {
            self.state.tell(Tone::Bad, "Clipboard unavailable");
        }
    }

    // ----- adding and deleting -----

    /// Take in what was typed, pasted or dropped. A single account gets its name
    /// confirmed; several come with theirs.
    fn take_in(&mut self, text: &str) {
        if let Some(files) = dropped_files(text) {
            self.state.job = Some(Job::ImportFiles(files));
            return;
        }
        match import::parse_input(text) {
            Ok(mut import) if import.accounts.len() == 1 && import.skipped.is_empty() => {
                let account = import.accounts.remove(0);
                self.state.form_error = None;
                let known = account.meta.issuer.is_some() || account.meta.account.is_some();
                self.state.add_name = if known {
                    account.meta.derive_name()
                } else {
                    String::new()
                };
                self.state.adding = Some(account);
                self.state.screen = Screen::AddName;
            }
            Ok(import) => self.state.job = Some(Job::Import(import)),
            Err(reason) if self.state.screen == Screen::AddForm => {
                self.state.form_error = Some(reason);
            }
            Err(reason) => self.state.tell(Tone::Bad, reason),
        }
    }

    fn add_form_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc => {
                self.state.clear_add_form();
                self.state.screen = Screen::List;
            }
            KeyCode::Tab => self.open_file_picker(),
            KeyCode::Char(c) => self.state.add_input.push(c),
            KeyCode::Backspace => {
                self.state.add_input.pop();
            }
            KeyCode::Enter if !self.state.add_input.trim().is_empty() => {
                let typed = self.state.add_input.clone();
                self.take_in(typed.trim());
            }
            _ => {}
        }
    }

    fn add_name_key(&mut self, key: KeyCode) {
        self.state.form_error = None;
        match key {
            KeyCode::Esc => self.state.screen = Screen::AddForm,
            KeyCode::Char(c) => self.state.add_name.push(c),
            KeyCode::Backspace => {
                self.state.add_name.pop();
            }
            KeyCode::Enter if self.state.add_name.trim().is_empty() => {
                self.state.form_error = Some("Name is required.".to_string());
            }
            KeyCode::Enter => self.state.job = Some(Job::Add),
            _ => {}
        }
    }

    fn delete_confirm_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('y' | 'Y') => self.state.job = Some(Job::Delete),
            KeyCode::Char('n' | 'N') | KeyCode::Esc => {
                self.state.deleting = None;
                self.state.screen = Screen::List;
            }
            _ => {}
        }
    }

    // ----- exporting -----

    /// Everything is checked at first, whatever the list was searched for: an
    /// export is often a backup.
    fn choose_exported(&mut self) {
        let entries = self.entries();
        if entries.is_empty() {
            return;
        }
        let selected = self.selected().map(|entry| entry.id.clone());
        let rank = entries
            .iter()
            .position(|e| Some(&e.id) == selected.as_ref());
        self.state.export_checked = vec![true; entries.len()];
        self.state.export_selected = rank.unwrap_or(0);
        self.state.screen = Screen::Export;
    }

    fn checked(&self) -> Vec<VaultEntry> {
        self.entries()
            .iter()
            .zip(&self.state.export_checked)
            .filter(|(_, checked)| **checked)
            .map(|(entry, _)| entry.clone())
            .collect()
    }

    fn export_key(&mut self, key: KeyCode) {
        let last = self.state.export_checked.len().saturating_sub(1);
        let selected = self.state.export_selected;
        match key {
            KeyCode::Esc => self.state.screen = Screen::List,
            KeyCode::Up | KeyCode::Char('k') => {
                self.state.export_selected = selected.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.state.export_selected = (selected + 1).min(last);
            }
            KeyCode::Char(' ') => {
                if let Some(checked) = self.state.export_checked.get_mut(selected) {
                    *checked = !*checked;
                }
            }
            KeyCode::Enter | KeyCode::Char('m' | 'u') => self.export(key),
            _ => {}
        }
    }

    fn export(&mut self, format: KeyCode) {
        let chosen = self.checked();
        if chosen.is_empty() {
            self.state.tell(Tone::Bad, "No accounts selected.");
            return;
        }
        let each = chosen
            .iter()
            .map(|entry| (entry.name.clone(), build_otpauth_uri(entry)));
        match format {
            // One QR code per account, which keeps every setting of each.
            KeyCode::Char('m') => self.show_qrs(each.collect(), Screen::Export),
            // To save them to a file, there is `tofa export --format uris`.
            KeyCode::Char('u') => {
                self.state.uris = each.map(|(name, uri)| (name, uri.into())).collect();
                self.state.uris_scroll = 0;
                self.state.screen = Screen::UriList;
            }
            _ => match tofa_core::build_selection_uri(&chosen) {
                Ok(uri) => {
                    let title = "Scan with your authenticator app".to_string();
                    self.show_qrs(vec![(title, uri)], Screen::Export);
                }
                Err(SelectionExportError::Empty) => {}
                Err(reason) => self.state.tell(Tone::Bad, reason.to_string()),
            },
        }
    }

    /// Show these URIs as QR codes, each under its title.
    fn show_qrs(&mut self, uris: Vec<(String, String)>, back: Screen) {
        let drawn: Result<Vec<_>, QrError> = uris
            .into_iter()
            .map(|(title, uri)| Ok((title, uri_to_qr_lines(&uri)?)))
            .collect();
        match drawn {
            Ok(qrs) => {
                self.state.qrs = qrs;
                self.state.qr_index = 0;
                self.state.qr_back = back;
                self.state.screen = Screen::Qr;
            }
            Err(QrError::TooMuchData) => self.state.tell(
                Tone::Bad,
                "These accounts do not fit in one QR code. Press m for one QR code each.",
            ),
            Err(error) => self.state.tell(Tone::Bad, error.to_string()),
        }
    }

    fn qr_key(&mut self, key: KeyCode) {
        let last = self.state.qrs.len().saturating_sub(1);
        let index = self.state.qr_index;
        match key {
            KeyCode::Esc => {
                self.state.screen = self.state.qr_back;
                self.state.qrs.clear();
            }
            KeyCode::Left | KeyCode::Char('h') => self.state.qr_index = index.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('l') => self.state.qr_index = (index + 1).min(last),
            _ => {}
        }
    }

    fn uri_list_key(&mut self, key: KeyCode) {
        let scroll = self.state.uris_scroll;
        let last = u16::try_from(2 * self.state.uris.len()).unwrap_or(u16::MAX);
        match key {
            KeyCode::Esc => {
                self.state.screen = Screen::Export;
                self.state.uris.clear();
            }
            KeyCode::Up | KeyCode::Char('k') => self.state.uris_scroll = scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => {
                self.state.uris_scroll = scroll.saturating_add(1).min(last);
            }
            KeyCode::Char('y') => {
                let uris: Vec<&str> = self.state.uris.iter().map(|(_, u)| u.as_str()).collect();
                let all = Zeroizing::new(uris.join("\n"));
                let success = format!("Copied {} URI(s) to clipboard", uris.len());
                self.copy(&all, success);
            }
            _ => {}
        }
    }

    // ----- picking files -----

    fn open_file_picker(&mut self) {
        self.state.fp_query.clear();
        self.state.fp_checked.clear();
        self.state.screen = Screen::FilePicker;
        self.enter_folder(std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    }

    fn enter_folder(&mut self, folder: PathBuf) {
        self.state.fp_entries = importable(&folder);
        self.state.fp_path = folder;
        self.state.fp_selected = 0;
    }

    fn file_picker_key(&mut self, key: KeyCode) {
        let visible = screens::file_picker::filtered(&self.state.fp_entries, &self.state.fp_query);
        let last = visible.len().saturating_sub(1);
        let highlighted = visible.get(self.state.fp_selected).map(|e| (*e).clone());
        let state = &mut self.state;
        match (key, highlighted) {
            (KeyCode::Esc | KeyCode::Tab, _) => {
                state.fp_checked.clear();
                state.screen = Screen::AddForm;
            }
            (KeyCode::Up, _) => state.fp_selected = state.fp_selected.saturating_sub(1),
            (KeyCode::Down, _) => state.fp_selected = (state.fp_selected + 1).min(last),
            // Only files can be checked: archives and pictures of several QR
            // codes already bring many accounts at once.
            (KeyCode::Char(' '), Some((name, false))) => {
                let file = state.fp_path.join(name);
                match state.fp_checked.iter().position(|checked| *checked == file) {
                    Some(rank) => drop(state.fp_checked.remove(rank)),
                    None => state.fp_checked.push(file),
                }
            }
            (KeyCode::Char(' '), _) => {}
            (KeyCode::Enter, Some((name, true))) => {
                let folder = match (name.as_str(), state.fp_path.parent()) {
                    ("..", Some(parent)) => parent.to_path_buf(),
                    _ => state.fp_path.join(name),
                };
                state.fp_query.clear();
                self.enter_folder(folder);
            }
            // The highlighted file counts as checked, so that Enter never
            // ignores the row the user is on.
            (KeyCode::Enter, file) => {
                let file = file.map(|(name, _)| state.fp_path.join(name));
                let mut files = state.fp_checked.clone();
                files.extend(file.filter(|file| !state.fp_checked.contains(file)));
                if !files.is_empty() {
                    state.job = Some(Job::ImportFiles(files));
                }
            }
            (KeyCode::Backspace, _) => {
                state.fp_query.pop();
                state.fp_selected = 0;
            }
            (KeyCode::Char(c), _) => {
                state.fp_query.push(c);
                state.fp_selected = 0;
            }
            _ => {}
        }
    }
}

/// The accounts whose name holds what is searched for, in the order of the vault.
fn listed<'a>(entries: &'a [VaultEntry], search: &str) -> Vec<&'a VaultEntry> {
    let search = search.to_lowercase();
    entries
        .iter()
        .filter(|entry| entry.name.to_lowercase().contains(&search))
        .collect()
}

/// The folders and the files to import of `folder`, and whether each is a folder.
fn importable(folder: &Path) -> Vec<(String, bool)> {
    let known = |path: &Path| {
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        import::EXTENSIONS.contains(&extension.to_lowercase().as_str())
    };
    let mut entries: Vec<(String, bool)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().to_string(),
                entry.path(),
            )
        })
        .filter(|(name, path)| !name.starts_with('.') && (path.is_dir() || known(path)))
        .map(|(name, path)| (name, path.is_dir()))
        .collect();
    entries.sort_by_key(|(name, is_folder)| (!is_folder, name.clone()));
    if folder.parent().is_some() {
        entries.insert(0, ("..".to_string(), true));
    }
    entries
}

/// The files dropped on the terminal, which pastes their paths the way a shell
/// would want them.
fn dropped_files(text: &str) -> Option<Vec<PathBuf>> {
    let whole = expand_home(PathBuf::from(text.trim()));
    if whole.is_file() {
        return Some(vec![whole]);
    }
    let files: Vec<PathBuf> = shell_words(text)
        .into_iter()
        .map(|word| expand_home(PathBuf::from(word)))
        .collect();
    (!files.is_empty() && files.iter().all(|file| file.is_file())).then_some(files)
}

/// `/a/b\ c '/d/e f'` → `/a/b c`, `/d/e f`
fn shell_words(text: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut quote = None;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        let word = words.last_mut().expect("there is always a word");
        match (c, quote) {
            (c, Some(q)) if c == q => quote = None,
            ('\'' | '"', None) => quote = Some(c),
            ('\\', None) => word.extend(chars.next()),
            (c, None) if c.is_whitespace() => words.push(String::new()),
            (c, _) => word.push(c),
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locking_forgets_what_was_being_typed() {
        let vault = PathBuf::from("/nowhere/vault.enc");
        let mut app = App::new(vault, None, Box::new(|_| true));
        app.state.add_input = "SECRET".to_string().into();
        app.lock();
        assert!(app.state.add_input.is_empty());
    }

    #[test]
    fn a_dropped_path_is_read_the_way_a_shell_would() {
        assert_eq!(
            shell_words(r#"/a/b\ c '/d/e f' "/g/h i" /j/k\'l "#),
            ["/a/b c", "/d/e f", "/g/h i", "/j/k'l"]
        );
    }
}
