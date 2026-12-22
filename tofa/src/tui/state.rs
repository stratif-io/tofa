//! What is on screen, and what is being typed. None of it survives a lock.

use ratatui::{layout::Rect, widgets::ListState};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use tofa_core::{Import, OtpSecret};
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Unlock,
    List,
    Fullscreen,
    AddForm,
    AddName,
    DeleteConfirm,
    FilePicker,
    Export,
    Qr,
    UriList,
}

/// Work that takes long enough to be announced before it starts.
pub enum Job {
    Add,
    Delete,
    Import(Import),
    ImportFiles(Vec<PathBuf>),
}

impl Job {
    #[must_use]
    pub fn announcement(&self) -> &'static str {
        match self {
            Self::Add | Self::Delete | Self::Import(_) => "Saving…",
            Self::ImportFiles(_) => "Reading…",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Mixed,
    Bad,
}

pub struct Toast {
    pub text: String,
    pub tone: Tone,
    /// When it goes away by itself. The others wait for a key or a click.
    pub until: Option<SystemTime>,
}

/// How long it takes to notice that all went well.
const GLANCE: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub struct AppState {
    pub screen: Screen,
    pub toast: Option<Toast>,
    pub job: Option<Job>,

    pub is_new_vault: bool,
    pub passphrase_input: Zeroizing<String>,
    pub unlock_confirming: bool,
    pub passphrase_confirm: Zeroizing<String>,
    pub unlock_error: Option<String>,

    /// Rank of the selected account among those on the list.
    pub selected: usize,
    pub search: String,
    /// Whether keys go to the search.
    pub searching: bool,
    pub codes_hidden: bool,
    /// Where the list was drawn and how far it had scrolled, to tell which
    /// account a click is on.
    pub list_area: Rect,
    pub list_scroll: ListState,

    /// A path, one or several URIs, or a secret.
    pub add_input: Zeroizing<String>,
    pub form_error: Option<String>,
    pub adding: Option<OtpSecret>,
    pub add_name: String,

    /// Id and name of the account to confirm the deletion of.
    pub deleting: Option<(String, String)>,

    pub export_checked: Vec<bool>,
    pub export_selected: usize,
    /// Title and content of each QR code to show.
    pub qrs: Vec<(String, Vec<String>)>,
    pub qr_index: usize,
    pub qr_back: Screen,
    /// Name and `otpauth://` URI of each account, shown as plain text so the
    /// user can select with the mouse natively or copy all with `y`.
    pub uris: Vec<(String, Zeroizing<String>)>,
    pub uris_scroll: u16,

    pub fp_path: PathBuf,
    pub fp_entries: Vec<(String, bool)>,
    pub fp_selected: usize,
    pub fp_query: String,
    /// Files explicitly checked by the user (Space-toggle). Holds full
    /// paths so a check survives navigating into other directories,
    /// letting the user compose a multi-folder import in one go.
    pub fp_checked: Vec<PathBuf>,

    pub revealing: bool,
    pub reveal_passphrase: Zeroizing<String>,
    pub secret_visible: bool,
}

impl AppState {
    /// Good news: seen at a glance, then gone.
    pub fn say(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            tone: Tone::Good,
            until: Some(SystemTime::now() + GLANCE),
        });
    }

    /// Something to read, which stays until a key or a click.
    pub fn tell(&mut self, tone: Tone, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            tone,
            until: None,
        });
    }

    pub fn hide_secret(&mut self) {
        self.revealing = false;
        self.reveal_passphrase = Zeroizing::default();
        self.secret_visible = false;
    }

    pub fn clear_add_form(&mut self) {
        self.add_input = Zeroizing::default();
        self.form_error = None;
        self.adding = None;
        self.add_name.clear();
        self.fp_query.clear();
        self.fp_checked.clear();
    }

    /// The rank of the account drawn at this place of the screen. Each account
    /// takes two lines, the second being a separator.
    #[must_use]
    pub fn account_at(&self, column: u16, row: u16) -> Option<usize> {
        if !self.list_area.contains((column, row).into()) {
            return None;
        }
        let line = usize::from(row - self.list_area.y);
        (line % 2 == 0).then_some(self.list_scroll.offset() + line / 2)
    }
}
