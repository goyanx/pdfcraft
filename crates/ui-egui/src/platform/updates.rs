//! Help ▸ Check for updates.
//!
//! This build does not ask a release server, download an update, or install one. The updater
//! object stays in the app so the window still builds, and [`PdfCraftApp::update_logic`] never
//! ticks it, so it cannot open a socket or run a downloaded helper.

use crate::PdfCraftApp;

/// Shown when someone asks for an update. English is the translation key.
const UPDATE_CHECKS_OFF: &str = "This build does not check for updates or contact a server.";

impl PdfCraftApp {
    /// Records a request to check at start. The next frame drops it; nothing is asked.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_startup_update_check(&mut self, on: bool) {
        self.startup_check = on;
    }

    /// Help ▸ Check for updates. Says that this build stays offline. It does not open a browser
    /// and does not ask a release server.
    pub fn check_for_updates(&mut self) {
        self.notify_tr(UPDATE_CHECKS_OFF);
    }

    /// One frame of the update flow. Drops any request to check or install, and does not tick
    /// the updater: ticking is what would ask GitHub or run a download.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn update_logic(&mut self, _ctx: &egui::Context) {
        self.startup_check = false;
        self.update_check_at_start = false;
        // A status read does not open a socket. It keeps the updater field in use without
        // `tick`, `check_now`, `check_at_start`, or `start_pending_update`.
        let _ = self.updater.status();
    }

    /// The web build has no updater. The menu item uses [`Self::check_for_updates`].
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn update_logic(&mut self, _ctx: &egui::Context) {}
}
