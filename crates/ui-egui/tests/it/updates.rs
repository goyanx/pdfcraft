//! Help ▸ Check for updates stays on the machine: a stand-in release source counts every ask,
//! and both startup and the menu item leave that count at zero.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use craft::host::Host;
use craft::ui::runtime::{env::WindowKey, toast};
use craft::update::stack_dialogs::{UpdateCheckDialog, UpdatePromptDialog};
use craft::update::updater::CheckSource;
use egui_kittest::Harness;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::settings::{PdfCraftSettings, import_json};

use crate::control::{info, services_asking};
use crate::support::AppHarness as _;

fn release(tag: &str) -> craft::update::Release {
    craft::update::Release {
        tag: tag.to_string(),
        version: craft::update::parse_version(tag),
        html_url: format!("https://github.com/storytold/pdfcraft/releases/tag/{tag}"),
        ..Default::default()
    }
}

/// A source that counts the times it is asked and always offers `v99.0.0`.
fn counting_source(calls: &Arc<AtomicUsize>) -> CheckSource {
    let calls = calls.clone();
    Arc::new(move || {
        calls.fetch_add(1, SeqCst);
        Ok(Some(release("v99.0.0")))
    })
}

fn app_asking(source: CheckSource) -> PdfCraftApp {
    let host = Arc::new(Host::builder(info()).build());
    let mut app = PdfCraftApp::with_host(host, services_asking(Some(source)));
    app.set_option(&egui::Context::default(), "language", "en").unwrap();
    app
}

fn started_with(settings: PdfCraftSettings) -> (Harness<'static, PdfCraftApp>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let source = counting_source(&calls);
    let h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = app_asking(source);
        app.set_startup_update_check(true);
        app.apply_settings(&settings);
        app.update_check_at_start = true;
        app
    });
    (h, calls)
}

fn update_dialog_open(h: &Harness<'static, PdfCraftApp>) -> bool {
    h.state().dialogs.is_open::<UpdateCheckDialog>() || h.state().dialogs.is_open::<UpdatePromptDialog>()
}

fn notice_says_offline(h: &Harness<'static, PdfCraftApp>) -> bool {
    toast::cards(&h.ctx, &WindowKey::main()).iter().any(|card| {
        let toast = &card.toast;
        let title = toast.title.as_ref().map(|text| text.as_str().to_owned());
        title
            .into_iter()
            .chain(std::iter::once(toast.message.as_str().to_owned()))
            .chain(toast.lines.iter().map(|line| line.as_str().to_owned()))
            .any(|text| text.contains("does not check for updates"))
    })
}

#[test]
fn a_release_source_is_not_asked_when_checking_for_updates() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe({
        let calls = calls.clone();
        move |cc| {
            crate::support::install_runtime(&cc.egui_ctx);
            app_asking(counting_source(&calls))
        }
    });
    h.run_steps(4);
    assert_eq!(calls.load(SeqCst), 0, "opening the window does not ask the release source");
    assert!(h.execute("help.check_updates"));
    h.run_steps(4);
    assert_eq!(calls.load(SeqCst), 0, "Help ▸ Check for updates does not ask the release source");
    assert!(!update_dialog_open(&h), "no update dialog is offered");
    assert!(notice_says_offline(&h), "the menu item says the build stays offline");
}

#[test]
fn a_saved_update_check_does_not_reach_the_network() {
    let (mut h, calls) = started_with(import_json(r#"{"update_check_at_start": true}"#).0);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(400);
    while std::time::Instant::now() < deadline {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(calls.load(SeqCst), 0, "a saved check-at-start and a startup request do not ask");
    assert!(!h.state().update_check_at_start, "the frame clears the saved request");
    assert!(!update_dialog_open(&h));
}

#[test]
fn saved_update_settings_stay_off() {
    let mut app = app_asking(counting_source(&Arc::new(AtomicUsize::new(0))));
    app.apply_settings(&import_json(r#"{"update_check_at_start": true, "check_updates_at_start": false}"#).0);
    assert!(!app.update_check_at_start);
    assert_eq!(app.settings_snapshot().layout.update_check_at_start, Some(false));
    let err = app.set_option(&egui::Context::default(), "update_check_at_start", "true").unwrap_err();
    assert!(err.contains("does not check for updates"), "{err}");
    assert!(!app.update_check_at_start);
}
