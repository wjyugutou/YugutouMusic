use nsh_core::prelude::*;

use super::MobileTab;

/// Pure view-layer transient UI signals (drawer/sheet/tab visibility and input drafts).
#[derive(Clone)]
pub struct UiState {
    pub mobile_tab: Signal<MobileTab>,
    pub show_account_panel: Signal<bool>,
    pub show_lyrics_drawer: Signal<bool>,
    pub show_driving_lyrics: Signal<bool>,
    pub show_mobile_sheet: Signal<bool>,
    pub show_mobile_lyrics: Signal<bool>,
    pub show_mobile_folder_drawer: Signal<bool>,
    pub show_mobile_search: Signal<bool>,
    pub scrub_preview_secs: Signal<Option<u64>>,
    pub folder_input: Signal<String>,
    pub search_query: Signal<String>,
}

impl Default for UiState {
    fn default() -> Self {
        Self::new()
    }
}

impl UiState {
    pub fn new() -> Self {
        Self {
            mobile_tab: signal(MobileTab::Favorites),
            show_account_panel: signal(false),
            show_lyrics_drawer: signal(true),
            show_driving_lyrics: signal(false),
            show_mobile_sheet: signal(false),
            show_mobile_lyrics: signal(false),
            show_mobile_folder_drawer: signal(false),
            show_mobile_search: signal(false),
            scrub_preview_secs: signal(None),
            folder_input: signal(String::new()),
            search_query: signal(String::new()),
        }
    }

    pub fn toggle_account_panel(&self) {
        let cur = self.show_account_panel.get_untracked();
        self.show_account_panel.set(!cur);
    }

    pub fn close_account_panel(&self) {
        self.show_account_panel.set(false);
    }

    pub fn toggle_lyrics_drawer(&self) {
        let cur = self.show_lyrics_drawer.get_untracked();
        self.show_lyrics_drawer.set(!cur);
    }

    pub fn open_lyrics_drawer(&self) {
        self.show_lyrics_drawer.set(true);
    }

    pub fn close_lyrics_drawer(&self) {
        self.show_lyrics_drawer.set(false);
    }

    pub fn toggle_driving_lyrics(&self) {
        let cur = self.show_driving_lyrics.get_untracked();
        self.show_driving_lyrics.set(!cur);
    }

    pub fn close_driving_lyrics(&self) {
        self.show_driving_lyrics.set(false);
    }

    pub fn open_mobile_sheet(&self) {
        self.show_mobile_sheet.set(true);
    }

    pub fn close_mobile_sheet(&self) {
        self.show_mobile_sheet.set(false);
    }

    pub fn toggle_mobile_lyrics(&self) {
        let cur = self.show_mobile_lyrics.get_untracked();
        self.show_mobile_lyrics.set(!cur);
    }

    #[allow(dead_code)]
    pub fn open_mobile_folder_drawer(&self) {
        self.show_mobile_folder_drawer.set(true);
    }

    #[allow(dead_code)]
    pub fn close_mobile_folder_drawer(&self) {
        self.show_mobile_folder_drawer.set(false);
    }

    #[allow(dead_code)]
    pub fn toggle_mobile_folder_drawer(&self) {
        let cur = self.show_mobile_folder_drawer.get_untracked();
        self.show_mobile_folder_drawer.set(!cur);
    }

    #[allow(dead_code)]
    pub fn toggle_mobile_search(&self) {
        let cur = self.show_mobile_search.get_untracked();
        self.show_mobile_search.set(!cur);
    }

    #[allow(dead_code)]
    pub fn close_mobile_search(&self) {
        self.show_mobile_search.set(false);
    }

    pub fn set_mobile_tab(&self, tab: MobileTab) {
        self.mobile_tab.set(tab);
    }

    pub fn set_scrub_preview_secs(&self, secs: Option<u64>) {
        self.scrub_preview_secs.set(secs);
    }

    pub fn clear_scrub_preview(&self) {
        self.scrub_preview_secs.set(None);
    }

    pub fn set_search_query(&self, query: String) {
        self.search_query.set(query);
    }

    pub fn set_folder_input(&self, input: String) {
        self.folder_input.set(input);
    }

    pub fn clear_folder_input(&self) {
        self.folder_input.set(String::new());
    }
}
