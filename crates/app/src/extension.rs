//! The browser extension's offer: at each start, until a browser's extension has reached the
//! app (the native host notes it: tdm_ipc::extension::seen), a window lists the browsers
//! installed and opens the extension's page in the one picked (addons.mozilla.org for Firefox
//! and its family, the Chrome Web Store for Chrome, Edge, Brave, Opera and Vivaldi), with the
//! tutorial that adds it by hand as the fallback. Chrome may ask by itself too: registering the
//! host also names the store's extension to it (crates/nmhost). "Don't ask again" stops the
//! offer; `/show extension` brings it back.
//!
//! Safari (macOS) has its extension in the app already (tools/safari): its row says "How to
//! Add", which opens the steps that turn on an extension Apple hasn't notarized.
//!
//! Where it stands (the browsers' folders, the extension's notes) is read beside the window,
//! never on its thread (#1218): a browser's folder can take seconds to answer (a sleeping disk,
//! a network home folder, macOS asking the person whether MDM may read another app's data), and
//! the window shows what it read last meanwhile.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use egui::{Pos2, Ui};

use crate::dialogs::{Outcome, window};
use crate::winui::{self, ButtonKind, r};

pub const W: f32 = 580.0;
const BANNER: f32 = 84.0;
const ROW: f32 = 38.0;
/// A browser's logo before its name: 16 points, the size of a list's icons.
const ICON: f32 = 16.0;
/// Safari's row (macOS), as Options and the native host name it.
const SAFARI: &str = "Apple Safari";

/// Per-browser installation & connection state shown in the wizard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallState {
    NotDetected,
    BrowserDetected,
    NotInstalled,
    #[allow(dead_code)]
    InstallationPageOpened,
    WaitingForUser,
    ExtensionInstalled,
    NativeHostConnected,
    InstallationFailed,
}

impl InstallState {
    pub fn label(self) -> &'static str {
        match self {
            InstallState::NotDetected => crate::i18n::t("Not Installed"),
            InstallState::BrowserDetected => crate::i18n::t("Detected"),
            InstallState::NotInstalled => crate::i18n::t("Not Installed"),
            InstallState::InstallationPageOpened => crate::i18n::t("Installation Page Opened"),
            InstallState::WaitingForUser => crate::i18n::t("Waiting for User"),
            InstallState::ExtensionInstalled => crate::i18n::t("Extension Installed"),
            InstallState::NativeHostConnected => crate::i18n::t("Native Host Connected"),
            InstallState::InstallationFailed => crate::i18n::t("Installation Failed"),
        }
    }
}

/// Whether to offer the extension at this start: browser integration on and registered (not a
/// portable copy, which registers nothing), no browser's extension seen yet, not refused.
pub fn worth_asking(settings: &crate::settings::Settings) -> bool {
    // Android: a phone's browsers take no add-on (links come through Share and Open with).
    !cfg!(target_os = "android")
        && !settings.extension_never_ask
        && settings.advanced_integration
        && tdm_ipc::portable_dir().is_none()
        && !tdm_ipc::extension::seen()
}

/// Resolves the Chromium unpacked extension directory (`extension\chromium` next to the exe,
/// or `target\extension\chromium` in a development checkout).
pub fn chromium_extension_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from));
    let mut candidates = Vec::new();
    if let Some(dir) = &exe_dir {
        candidates.push(dir.join("extension").join("chromium"));
        if let Some(parent) = dir.parent() {
            candidates.push(parent.join("extension").join("chromium"));
        }
    }
    candidates.push(PathBuf::from(r"target\extension\chromium"));
    candidates.push(PathBuf::from("extension"));
    candidates
        .into_iter()
        .find(|d| d.join("manifest.json").is_file())
}

/// Resolves the Firefox `.xpi` package (`extension\tdm-firefox.xpi` next to the exe,
/// or `target\extension\tdm-firefox.xpi` in a development checkout).
pub fn firefox_xpi_path() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from));
    let mut candidates = Vec::new();
    if let Some(dir) = &exe_dir {
        candidates.push(dir.join("extension").join("tdm-firefox.xpi"));
        if let Some(parent) = dir.parent() {
            candidates.push(parent.join("extension").join("tdm-firefox.xpi"));
        }
    }
    candidates.push(PathBuf::from(r"target\extension\tdm-firefox.xpi"));
    candidates.into_iter().find(|p| p.is_file())
}

/// Returns the browser's built-in extensions management URL.
pub fn browser_extensions_page(name: &str) -> &'static str {
    if is_gecko(name) {
        return "about:addons";
    }
    match name {
        "Microsoft Edge" => "edge://extensions",
        "Brave" => "brave://extensions",
        "Opera" => "opera://extensions",
        "Vivaldi" => "vivaldi://extensions",
        _ => "chrome://extensions",
    }
}

/// Returns `(url, is_store_listing)` for installing the extension in `name`.
/// Uses the official store listing when configured, or falls back to the browser's extensions page.
pub fn install_url_for(name: &str) -> (String, bool) {
    if is_gecko(name) {
        if let Some(url) = tdm_ipc::extension::firefox_page() {
            return (url, true);
        }
        return ("about:addons".to_owned(), false);
    }
    if let Some(url) = tdm_ipc::extension::store_page() {
        return (url, true);
    }
    (browser_extensions_page(name).to_owned(), false)
}

pub struct Extension {
    /// The browsers installed: name and program. Empty: one row for the system's browser.
    browsers: Vec<(String, Option<PathBuf>)>,
    /// Where it stands, read beside the window (once a second, and again once a Set it up
    /// finished: its key is [`set_up_runs`]), and what was read last. None before the first
    /// answer ("Checking...").
    status: crate::launch::Asked<u64, Status>,
    shown: Option<Status>,
    /// What reads it ([`Status::read`]; a test's slow one).
    read: fn() -> Status,
    /// The steps that add Safari's extension, while that window is open.
    steps: Option<SafariSteps>,
    /// The browsers installed, looked for beside the window's thread (#1292: each is a program
    /// on the disk), when they didn't come within [`FIRST_WAIT`]: one row for the system's
    /// browser until then.
    finding: Option<std::sync::mpsc::Receiver<Browsers>>,
    /// Browsers whose installation or extensions page was opened in this session.
    opened: HashSet<String>,
    /// Browsers whose launch failed, with the error message.
    failed: HashMap<String, String>,
    /// Selected browser index for contextual instructions and "Open Browser Extension Page".
    selected: usize,
    /// Whether the user toggled the toolbar pin reminder.
    pin_toolbar_tip: bool,
    /// Real-time status log lines driven by actual detection/verification events.
    events: Vec<String>,
}

/// The browsers installed: name and program (none for Safari, which comes with macOS).
type Browsers = Vec<(String, Option<PathBuf>)>;

/// How often the window reads where it stands again: the host marks the extension seen when a
/// browser starts it.
const LOOK_EVERY: Duration = Duration::from_secs(1);
/// How long a window waits for its very first read (none after): a read that answers at once,
/// as nearly all do, is shown at once, without a "Checking..." frame first.
const FIRST_WAIT: Duration = Duration::from_millis(100);

/// What the extension's window shows of where it stands, read beside it ([`Status::read`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Status {
    /// A browser's extension has reached the app.
    connected: bool,
    /// The browsers whose extension has (Options' names, tdm_ipc::extension::seen_browsers).
    seen: Vec<String>,
    /// The browsers can find the app (the native host is registered).
    registered: bool,
    /// Manifest validation issues (wrong path, missing allowed_origins/allowed_extensions).
    manifest_issues: Vec<String>,
    /// Extension package files exist on disk (Chromium manifest or Firefox XPI).
    extension_files_ok: bool,
    /// Main TDM application is running (or this process is the main app).
    app_running: bool,
    /// macOS kept MDM out of a browser's folder, when reading it or setting it up.
    refused: Option<Refused>,
}

impl Status {
    /// Read from the disk: the extension's notes in the data folder, the browsers' folders. May
    /// wait (#1218): never on the window's thread.
    fn read() -> Status {
        let registration = registration();
        let registered = registration == Registration::Ready;
        #[cfg(windows)]
        let manifest_issues = if registered {
            crate::win32::host_manifest_issues()
        } else {
            Vec::new()
        };
        #[cfg(not(windows))]
        let manifest_issues = Vec::new();
        let extension_files_ok = chromium_extension_dir().is_some() || firefox_xpi_path().is_some();
        let app_running = tdm_ipc::app_pid().is_some() || tdm_ipc::instance_lock().is_none();
        Status {
            connected: tdm_ipc::extension::seen(),
            seen: seen_names(),
            registered,
            manifest_issues,
            extension_files_ok,
            app_running,
            refused: if registered {
                None
            } else {
                refused_now(&registration)
            },
        }
    }
}

/// Whether `row` (a browser as the window lists it) is among the browsers seen (as Options
/// names them). Vivaldi, Chromium, Helium, Thorium and Arc say they are Chrome (no brand of
/// their own, or Chrome's on purpose): they share Chrome's status. Firefox's forks give their
/// own name (`capture::browser_named`).
fn is_seen(seen: &[String], row: &str) -> bool {
    let named = match row {
        "Brave" => "Brave Browser",
        "Vivaldi" | "Chromium" | "Helium" | "Thorium" | "Arc" => "Google Chrome",
        other => other,
    };
    seen.iter().any(|b| b == named)
}

/// A row for a browser of Firefox's family (Firefox, Zen, LibreWolf …): it gets the add-on's
/// page on addons.mozilla.org, not the Chrome Web Store.
fn is_gecko(row: &str) -> bool {
    tdm_ipc::browsers::named(row).is_some_and(|b| b.family == tdm_ipc::browsers::Family::Gecko)
}

impl Extension {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        crate::launch::spawn("browsers", move || {
            let _ = tx.send(Self::installed());
        });
        match rx.recv_timeout(FIRST_WAIT) {
            Ok(browsers) => Self::with_reader(browsers, Status::read),
            Err(_) => {
                let mut window = Self::with_reader(vec![(String::new(), None)], Status::read);
                window.finding = Some(rx);
                window
            }
        }
    }

    /// The browsers looked for beside the window's thread, once they are in ([`Extension::new`]).
    fn found(&mut self, repaint: Option<&egui::Context>) {
        use std::sync::mpsc::TryRecvError;
        match self.finding.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok(browsers)) => {
                self.finding = None;
                self.browsers = browsers;
                self.selected = 0;
                let names: Vec<String> = self
                    .browsers
                    .iter()
                    .filter(|(n, _)| !n.is_empty())
                    .map(|(n, _)| n.clone())
                    .collect();
                for name in names {
                    self.push_event(format!("{name} detected."));
                }
            }
            Some(Err(TryRecvError::Disconnected)) => self.finding = None,
            Some(Err(TryRecvError::Empty)) => {
                if let Some(ctx) = repaint {
                    ctx.request_repaint_after(Duration::from_millis(50));
                }
            }
            None => {}
        }
    }

    /// Re-runs browser detection and native host verification on a background thread.
    pub fn retry_detection(&mut self) {
        self.push_event("Detecting installed browsers...".to_owned());
        let (tx, rx) = std::sync::mpsc::channel();
        crate::launch::spawn("browsers-retry", move || {
            let _ = tx.send(Self::installed());
        });
        self.finding = Some(rx);
        self.shown = None;
        self.status = crate::launch::Asked::default();
    }

    fn push_event(&mut self, msg: String) {
        if self.events.last().map(String::as_str) != Some(msg.as_str()) {
            self.events.push(msg);
            if self.events.len() > 8 {
                self.events.remove(0);
            }
        }
    }

    /// The browsers installed, name and program, in the table's order: each one's program is
    /// looked for on the disk.
    fn installed() -> Browsers {
        #[cfg(windows)]
        let found = crate::win32::browsers();
        #[cfg(unix)]
        let found = crate::unix::browsers();
        let mut browsers: Vec<_> = found.into_iter().map(|(n, p)| (n, Some(p))).collect();

        // The table's order (Chrome first, its button the accent one), others after.
        browsers.sort_by_key(|(n, _)| {
            tdm_ipc::browsers::BROWSERS
                .iter()
                .position(|b| b.name == n.as_str())
                .unwrap_or(usize::MAX)
        });
        // Safari comes with the app (macOS only): a row of its own, after the others.
        if safari_here() {
            browsers.push((SAFARI.to_owned(), None));
        }
        if browsers.is_empty() {
            browsers.push((String::new(), None));
        }
        browsers
    }

    /// The window for `browsers`, where it stands read by `read`.
    fn with_reader(browsers: Vec<(String, Option<PathBuf>)>, read: fn() -> Status) -> Self {
        let mut events = vec!["Detecting installed browsers...".to_owned()];
        for (name, _) in &browsers {
            if !name.is_empty() {
                events.push(format!("{name} detected."));
            }
        }
        Extension {
            browsers,
            status: crate::launch::Asked::default(),
            shown: None,
            read,
            steps: None,
            finding: None,
            opened: HashSet::new(),
            failed: HashMap::new(),
            selected: 0,
            pin_toolbar_tip: false,
            events,
        }
    }

    /// Computes the accurate installation & connection state for a browser row.
    fn browser_state(&self, name: &str, program: Option<&PathBuf>, status: &Status) -> InstallState {
        if name.is_empty() || (program.is_none() && name != SAFARI) {
            return InstallState::NotDetected;
        }
        if is_seen(&status.seen, name) {
            return if status.registered && status.manifest_issues.is_empty() {
                InstallState::NativeHostConnected
            } else {
                InstallState::ExtensionInstalled
            };
        }
        if self.failed.contains_key(name) {
            return InstallState::InstallationFailed;
        }
        if self.opened.contains(name) {
            return InstallState::WaitingForUser;
        }
        if !status.registered || !status.manifest_issues.is_empty() {
            return InstallState::BrowserDetected;
        }
        InstallState::NotInstalled
    }

    /// Opens the store listing or extensions management page in `program` (or default browser).
    fn launch_install(&mut self, name: &str, program: Option<&PathBuf>, force_extensions_page: bool) {
        let (url, is_store) = if force_extensions_page {
            (browser_extensions_page(name).to_owned(), false)
        } else {
            install_url_for(name)
        };
        let label = if is_store {
            if is_gecko(name) {
                "Opening Mozilla Add-ons..."
            } else {
                "Opening Chrome Web Store..."
            }
        } else {
            "Opening browser extensions page..."
        };
        self.push_event(label.to_owned());
        self.failed.remove(name);
        let launched = match program {
            Some(p) => {
                if p.is_file() {
                    #[cfg(windows)]
                    crate::win32::open_in(p, &url);
                    #[cfg(unix)]
                    crate::unix::open_in(p, &url);
                    Ok(())
                } else {
                    Err(format!("{} not found", p.display()))
                }
            }
            None => {
                crate::launch::open(&url);
                Ok(())
            }
        };
        match launched {
            Ok(()) => {
                self.opened.insert(name.to_owned());
                self.push_event("Waiting for extension installation...".to_owned());
            }
            Err(err) => {
                self.failed.insert(name.to_owned(), err);
            }
        }
    }

    /// Where it stands, never waiting for the disk (only for the very first read, at most
    /// [`FIRST_WAIT`]): the last read's answer while the next is under way, one at a time, and
    /// None before the first. `repaint` is woken when an answer that differs comes.
    fn follow(&mut self, repaint: Option<&egui::Context>) -> Option<&Status> {
        self.found(repaint);
        let read = self.read;
        if let Some(status) =
            self.status
                .get_or_last(&set_up_runs(), LOOK_EVERY, FIRST_WAIT, repaint, move |_| {
                    read()
                })
        {
            self.shown = Some(status);
        }
        self.shown.as_ref()
    }

    /// The Safari steps, open at once (`/show safari-steps`: screenshots).
    pub fn open_safari_steps(&mut self) {
        self.steps = Some(SafariSteps);
    }

    /// Open until closed; Done when "Don't ask again" was pressed.
    pub fn show(&mut self, ctx: &egui::Context) -> Outcome<()> {
        self.follow(Some(ctx));
        ctx.request_repaint_after(LOOK_EVERY);
        let h = self.planned_height(ctx);
        let extra = crate::dialogs::grow_extra(ctx, "extension-banner");
        let mut answer = None;
        let mut open_steps = false;
        let outcome = window(
            ctx,
            "extension",
            // i18n: title of the window that offers the browser extension
            "Tiya Download Manager - Browser Integration",
            [W, h + extra],
            false,
            winui::BG(),
            |ui, o| {
                self.body(ui, o, W, h, &mut answer, &mut open_steps);
                match answer.take() {
                    Some(true) => Outcome::Done(()),
                    Some(false) => Outcome::Closed,
                    // Escape closes the steps first, when they are open.
                    None if self.steps.is_none() && winui::escape_pressed(ui) => Outcome::Closed,
                    None => Outcome::Open,
                }
            },
        );
        if open_steps && self.steps.is_none() {
            self.steps = Some(SafariSteps);
        }
        if let Some(steps) = &mut self.steps
            && !matches!(steps.show(ctx), Outcome::Open)
        {
            self.steps = None;
        }
        outcome
    }

    /// Renders the wizard directly inside the root viewport for standalone `--browser-setup` mode.
    pub fn show_standalone(&mut self, ui: &mut egui::Ui) -> Outcome<()> {
        let ctx = ui.ctx().clone();
        self.follow(Some(&ctx));
        ctx.request_repaint_after(LOOK_EVERY);
        let h = self.planned_height(&ctx);
        let extra = crate::dialogs::grow_extra(&ctx, "extension-banner");
        let total_h = h + extra;
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(W, total_h)));
        let mut answer = None;
        let mut open_steps = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(winui::BG()))
            .show(ui, |ui| {
                let o = ui.min_rect().min;
                self.body(ui, o, W, h, &mut answer, &mut open_steps);
            });
        if open_steps && self.steps.is_none() {
            self.steps = Some(SafariSteps);
        }
        if let Some(steps) = &mut self.steps
            && !matches!(steps.show(&ctx), Outcome::Open)
        {
            self.steps = None;
        }
        match answer.take() {
            Some(true) => Outcome::Done(()),
            Some(false) => Outcome::Closed,
            None if self.steps.is_none()
                && ctx.input(|i| i.key_pressed(egui::Key::Escape)) =>
            {
                Outcome::Closed
            }
            None => Outcome::Open,
        }
    }

    fn planned_height(&self, ctx: &egui::Context) -> f32 {
        BANNER
            + 12.0
            + self.browsers.len() as f32 * ROW
            + 235.0
            + crate::dialogs::grow_extra(ctx, "extension-status")
    }

    fn body(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        w: f32,
        h: f32,
        answer: &mut Option<bool>,
        open_steps: &mut bool,
    ) {
        let p = ui.painter().clone();
        // The banner: the logo, what the extension does, and how.
        let extra = winui::banner(ui, &p, o, w, "extension-banner", headline(), subline());
        let o = o + egui::vec2(0.0, extra);
        let (connected, lines) = self.content(ui, o, w, BANNER + 12.0, open_steps);
        crate::dialogs::grow_px(
            ui.ctx(),
            "extension-status",
            14.0 * lines.saturating_sub(4) as f32,
        );
        winui::etched_h(&p, o.x + 16.0, o.y + h - 46.0, w - 32.0);
        let y = h - 36.0;
        by_hand(ui, &p, o.x + 18.0, o.y + y + 17.0);
        let row: Vec<(&str, f32)> = if connected {
            vec![("Finish", 96.0)]
        } else {
            vec![
                ("Don't ask again", 126.0),
                ("Skip for Now", 106.0),
                ("Finish", 86.0),
            ]
        };
        let placed = winui::buttons_to_right(&p, w - 18.0, 8.0, &row, 190.0);
        let finish_at = placed[placed.len() - 1];
        let finish = winui::button(
            ui,
            r(o, finish_at.0, y, finish_at.1, 25.0),
            "Finish",
            if connected {
                ButtonKind::Accent
            } else {
                ButtonKind::Default
            },
            false,
            None,
        );
        if finish.clicked() || winui::enter_pressed(ui) {
            *answer = Some(false);
        }
        if !connected {
            let never = winui::button(
                ui,
                r(o, placed[0].0, y, placed[0].1, 25.0),
                "Don't ask again",
                ButtonKind::Normal,
                false,
                None,
            );
            if never.clicked() {
                *answer = Some(true);
            }
            let skip = winui::button(
                ui,
                r(o, placed[1].0, y, placed[1].1, 25.0),
                "Skip for Now",
                ButtonKind::Normal,
                false,
                None,
            );
            if skip.clicked() {
                *answer = Some(false);
            }
        }
    }

    /// The first start's setup page (setup.rs): the browsers' rows and where it stands, as in
    /// this window, `w` wide under English origin `o`, and the tutorial's link. Its height. Safari's
    /// steps open in their own window ([`Extension::steps_window`]).
    pub fn page(&mut self, ui: &mut Ui, o: Pos2, w: f32) -> f32 {
        self.follow(Some(ui.ctx()));
        ui.ctx().request_repaint_after(LOOK_EVERY);
        let mut open_steps = false;
        let (_, lines) = self.content(ui, o, w, PAGE_TOP, &mut open_steps);
        if open_steps && self.steps.is_none() {
            self.steps = Some(SafariSteps);
        }
        let p = ui.painter().clone();
        let y = PAGE_TOP + self.browsers.len() as f32 * ROW + 175.0 + 14.0 * lines.max(1) as f32;
        by_hand(ui, &p, o.x + 18.0, o.y + y + 14.0);
        y + 24.0
    }

    /// Safari's steps, in their own window while asked for from the setup's page.
    pub fn steps_window(&mut self, ctx: &egui::Context) {
        if let Some(steps) = &mut self.steps
            && !matches!(steps.show(ctx), Outcome::Open)
        {
            self.steps = None;
        }
    }

    /// Renders browser cards, action buttons, verification checks, and contextual instructions.
    fn content(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        w: f32,
        top: f32,
        open_steps: &mut bool,
    ) -> (bool, usize) {
        let p = ui.painter().clone();
        let (ink, muted) = (winui::TEXT(), winui::MUTED());
        let status = self.shown.clone();
        let known = status.is_some();
        let status_val = status.unwrap_or(Status {
            registered: true,
            extension_files_ok: true,
            app_running: true,
            ..Status::default()
        });
        let connected = status_val.connected;
        let registered = status_val.registered;
        let manifest_ok = status_val.manifest_issues.is_empty();
        let refused = status_val.refused.clone();

        if connected && registered && manifest_ok {
            self.push_event("Extension connection verified.".to_owned());
            self.push_event("Browser integration completed!".to_owned());
        } else if registered && manifest_ok && known {
            self.push_event("Native messaging registered.".to_owned());
        }

        let mut install_clicked: Option<(usize, String, Option<PathBuf>, bool)> = None;
        let mut install_all = false;

        let browsers_snapshot = self.browsers.clone();
        for (k, (name, program)) in browsers_snapshot.iter().enumerate() {
            let y = top + k as f32 * ROW;
            let state = self.browser_state(name, program.as_ref(), &status_val);
            let shown_name = if name.is_empty() {
                crate::i18n::t("Your browser")
            } else {
                name.as_str()
            };

            // Subtle card highlight for selected or connected row.
            let card_rect = r(o, 16.0, y, w - 32.0, ROW - 4.0);
            if k == self.selected {
                p.rect_stroke(
                    card_rect,
                    4.0,
                    egui::Stroke::new(1.0, winui::accent()),
                    egui::StrokeKind::Inside,
                );
            }

            winui::browser_icon(
                ui,
                &p,
                name,
                program.as_deref(),
                egui::Rect::from_min_size(
                    egui::pos2(o.x + 24.0, o.y + y + 9.0),
                    egui::vec2(ICON, ICON),
                ),
                muted,
            );
            let name_rc = winui::text_font(
                &p,
                winui::tahoma_bold(),
                o.x + 24.0 + ICON + 8.0,
                o.y + y + 17.0,
                shown_name,
                ink,
            );
            winui::readable(ui, name_rc, ("extension", "name", k), shown_name);
            if ui
                .interact(
                    r(o, 16.0, y, w - 180.0, ROW - 4.0),
                    ui.make_persistent_id(("extension-select", k)),
                    egui::Sense::click(),
                )
                .clicked()
            {
                self.selected = k;
            }

            let safari = name == SAFARI;
            let label = match state {
                _ if safari => "How to Add",
                InstallState::InstallationFailed => "Retry",
                InstallState::NativeHostConnected => "Open Page",
                _ => "Install Extension",
            };
            let (add_x, add_w) =
                winui::buttons_to_right(&p, w - 24.0, 8.0, &[(label, 128.0)], 190.0)[0];

            let (state_color, state_mark) = match state {
                InstallState::NativeHostConnected => (winui::SUCCESS(), Some(crate::icons::Mark::Ok)),
                InstallState::ExtensionInstalled => (egui::Color32::from_rgb(200, 130, 0), None),
                InstallState::InstallationFailed => (winui::ERROR(), None),
                InstallState::WaitingForUser | InstallState::InstallationPageOpened => {
                    (winui::accent(), None)
                }
                _ => (muted, None),
            };
            let state_text = state.label();
            let state_rc = if let Some(mark) = state_mark {
                winui::marked_text_right(
                    ui,
                    &p,
                    o.x + add_x - 10.0,
                    o.y + y + 17.0,
                    mark,
                    state_text,
                    state_color,
                )
            } else {
                winui::text_right(&p, o.x + add_x - 10.0, o.y + y + 17.0, state_text, state_color).0
            };
            winui::readable(ui, state_rc, ("extension", "state", k), state_text);

            let add = winui::button(
                ui,
                r(o, add_x, y + 4.0, add_w, 25.0),
                label,
                if state == InstallState::NativeHostConnected {
                    ButtonKind::Normal
                } else if k == 0 {
                    ButtonKind::Accent
                } else {
                    ButtonKind::Normal
                },
                false,
                None,
            );
            if !name.is_empty() {
                let spoken = format!("{label} ({name})");
                winui::name(&add, &spoken);
            }
            if add.clicked() {
                self.selected = k;
                if safari {
                    *open_steps = true;
                } else {
                    install_clicked = Some((k, name.clone(), program.clone(), false));
                }
            }
        }

        if let Some((_, name, program, force_page)) = install_clicked {
            self.launch_install(&name, program.as_ref(), force_page);
        }

        // Action bar: Install All Available Browsers, Open Browser Extension Page, Open Extension Folder, Retry Detection.
        let bar_y = top + browsers_snapshot.len() as f32 * ROW + 8.0;
        let has_unconnected = browsers_snapshot.iter().any(|(n, p)| {
            !n.is_empty()
                && n != SAFARI
                && self.browser_state(n, p.as_ref(), &status_val) != InstallState::NativeHostConnected
        });
        let action_row: [(&str, f32); 3] = [
            ("Install All Available Browsers", 180.0),
            ("Open Browser Extension Page", 170.0),
            ("Open Extension Folder", 145.0),
        ];
        let mut x = 18.0;
        for (idx, (lbl, min_w)) in action_row.iter().enumerate() {
            let bw = (*min_w).min((w - 52.0) / 3.0);
            let kind = if idx == 0 && has_unconnected && !connected {
                ButtonKind::Accent
            } else {
                ButtonKind::Normal
            };
            let btn = winui::button(ui, r(o, x, bar_y, bw, 25.0), lbl, kind, false, None);
            if btn.clicked() {
                match idx {
                    0 => install_all = true,
                    1 => {
                        if let Some((name, program)) = browsers_snapshot.get(self.selected) {
                            self.launch_install(name, program.as_ref(), true);
                        }
                    }
                    2 => {
                        if let Some(dir) = chromium_extension_dir() {
                            crate::launch::open(&dir);
                        } else if let Some(xpi) = firefox_xpi_path()
                            && let Some(parent) = xpi.parent()
                        {
                            crate::launch::open(parent);
                        } else {
                            crate::help::open_page(tdm_ipc::extension::GUIDE_DOC);
                        }
                    }
                    _ => {}
                }
            }
            x += bw + 8.0;
        }

        if install_all {
            for (name, program) in &browsers_snapshot {
                if !name.is_empty()
                    && name != SAFARI
                    && self.browser_state(name, program.as_ref(), &status_val)
                        != InstallState::NativeHostConnected
                {
                    self.launch_install(name, program.as_ref(), false);
                }
            }
        }

        // Second mini-row: Retry Detection + Verification summary
        let retry_y = bar_y + 32.0;
        let retry_btn = winui::button(
            ui,
            r(o, 18.0, retry_y, 120.0, 24.0),
            "Retry Detection",
            ButtonKind::Normal,
            false,
            None,
        );
        if retry_btn.clicked() {
            self.retry_detection();
        }

        let host_ok = registered && manifest_ok;
        let verify_summary = format!(
            "{}  |  {}  |  {}",
            if host_ok {
                "Native Host: Registered"
            } else {
                "Native Host: Missing/Invalid"
            },
            if status_val.extension_files_ok {
                "Extension Files: Present"
            } else {
                "Extension Files: Missing"
            },
            if connected {
                "Connection: Verified"
            } else {
                "Connection: Waiting"
            }
        );
        winui::text(
            &p,
            o.x + 148.0,
            o.y + retry_y + 12.0,
            &verify_summary,
            if host_ok && connected {
                winui::SUCCESS()
            } else if !host_ok {
                winui::ERROR()
            } else {
                muted
            },
        );

        // Status / Guidance / Success block
        let y = retry_y + 36.0;
        let mut lines;
        if !registered || !manifest_ok {
            let (fix_x, fix_w) =
                winui::buttons_to_right(&p, w - 18.0, 8.0, &[("Set it up", 110.0)], 180.0)[0];
            let why = if let Some(refused) = &refused {
                format!("{} {}", refused_line(refused), refused_how())
            } else if let Some(issue) = status_val.manifest_issues.first() {
                format!("Native messaging manifest issue: {issue}")
            } else {
                crate::i18n::t(
                    "Browser integration isn't set up on this computer, so no browser can reach Tiya Download Manager yet.",
                )
                .to_owned()
            };
            lines = winui::readable_paragraph(
                ui,
                &p,
                o.x + 18.0,
                o.y + y,
                &why,
                winui::ERROR(),
                o.x + fix_x - 10.0,
                14.0,
                ("extension", "why"),
            );
            let fix = winui::button(
                ui,
                r(o, fix_x, y - 4.0, fix_w, 25.0),
                "Set it up",
                ButtonKind::Accent,
                false,
                None,
            );
            if fix.clicked() {
                set_up(ui.ctx());
            }
        } else if !known {
            lines = winui::readable_paragraph(
                ui,
                &p,
                o.x + 18.0,
                o.y + y,
                crate::i18n::t("Detecting installed browsers and verifying native messaging..."),
                muted,
                o.x + w - 18.0,
                14.0,
                ("extension", "status"),
            );
        } else if connected {
            let success_msg = crate::i18n::t(
                "Browser integration completed! Browser downloads will now be captured automatically by Tiya Download Manager.",
            );
            lines = winui::readable_paragraph(
                ui,
                &p,
                o.x + 18.0,
                o.y + y,
                success_msg,
                winui::SUCCESS(),
                o.x + w - 18.0,
                14.0,
                ("extension", "status"),
            );
            let tip_y = y + 14.0 * lines.max(1) as f32 + 8.0;
            winui::checkbox(
                ui,
                egui::pos2(o.x + 18.0, o.y + tip_y),
                &mut self.pin_toolbar_tip,
                "Pin the Tiya extension icon to your browser toolbar for quick status & recent downloads",
                true,
            );
            if self.pin_toolbar_tip {
                lines += winui::readable_paragraph(
                    ui,
                    &p,
                    o.x + 38.0,
                    o.y + tip_y + 22.0,
                    "Click the Extensions (puzzle) icon in your browser toolbar and click the Pin icon next to Tiya Download Manager.",
                    muted,
                    o.x + w - 18.0,
                    14.0,
                    ("extension", "pintip"),
                ) + 2;
            } else {
                lines += 2;
            }
        } else {
            let selected_name = browsers_snapshot
                .get(self.selected)
                .map(|(n, _)| n.as_str())
                .unwrap_or("");
            let (_, is_store) = install_url_for(selected_name);
            let guide = if is_store {
                crate::i18n::t(
                    "Click Install Extension to open the official store listing, then confirm installation. This wizard will verify the connection automatically.",
                )
                .to_owned()
            } else if is_gecko(selected_name) {
                let xpi = firefox_xpi_path()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| r"extension\tdm-firefox.xpi".to_owned());
                format!(
                    "Firefox unpacked/dev setup: Open about:addons → gear icon → Install Add-on From File... and choose: {xpi} (Note: temporary add-ons in about:debugging disappear when Firefox restarts.)"
                )
            } else {
                let dir = chromium_extension_dir()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| r"extension\chromium".to_owned());
                let page = browser_extensions_page(selected_name);
                format!(
                    "Unpacked extension setup: Open {page}, enable Developer mode, click Load unpacked, and select: {dir}"
                )
            };
            lines = winui::readable_paragraph(
                ui,
                &p,
                o.x + 18.0,
                o.y + y,
                &guide,
                muted,
                o.x + w - 18.0,
                14.0,
                ("extension", "status"),
            );
        }
        (connected, lines)
    }
}

/// The window's headline (and the setup page's, setup.rs).
pub fn headline() -> &'static str {
    // i18n: the headline of the window that offers the browser extension
    crate::i18n::t("Connect Tiya Download Manager to Your Browser")
}

/// The window's subline under its headline.
pub fn subline() -> &'static str {
    crate::i18n::t(
        "Install the Tiya browser extension to automatically capture downloads and manage them through Tiya Download Manager.",
    )
}

/// The browsers' rows on the setup's page start this far below its top.
const PAGE_TOP: f32 = 12.0;

/// The fallback, when a store can't be used (a managed browser, a store turned off): the link to
/// the tutorial that adds it by hand, at English `x` and `baseline`.
fn by_hand(ui: &Ui, p: &egui::Painter, x: f32, baseline: f32) {
    if tdm_ipc::extension::store_page().is_some()
        && winui::link(
            ui,
            p,
            x,
            baseline,
            // i18n: link in the browser extension's window: the tutorial that adds it without the browser's store
            "Install it by hand",
            "by-hand",
        )
    {
        crate::help::open_page(tdm_ipc::extension::GUIDE_DOC);
    }
}

/// Is Safari on this computer (macOS)? Its extension is in the app.
fn safari_here() -> bool {
    cfg!(target_os = "macos")
        && [
            "/Applications/Safari.app",
            "/System/Cryptexes/App/System/Applications/Safari.app",
        ]
        .iter()
        .any(|p| std::path::Path::new(p).exists())
}

/// The steps that turn Safari's extension on. It is in the app, but an app Apple has not
/// notarized (a build of our own, the experimental downloads) has Safari list its extension only
/// while it allows unsigned ones, which it forgets each time it quits.
pub struct SafariSteps;

impl SafariSteps {
    pub fn show(&mut self, ctx: &egui::Context) -> Outcome<()> {
        // The banner and the steps are taller than planned in a language that wraps them.
        let extra = crate::dialogs::grow_extra(ctx, "safari-banner")
            + crate::dialogs::grow_extra(ctx, "safari-steps");
        let h = BANNER + 18.0 + STEPS.len() as f32 * STEP + 10.0 + NOTE + 54.0;
        window(
            ctx,
            "safari-steps",
            // i18n: title of the window that shows how to turn on the Safari extension
            "Add the extension to Safari",
            [W, h + extra],
            false,
            winui::BG(),
            |ui, o| {
                let h = h + extra;
                let p = ui.painter().clone();
                let banner_extra = winui::banner(
                    ui,
                    &p,
                    o,
                    W,
                    "safari-banner",
                    // i18n: the headline of the window that shows how to turn on the Safari extension
                    crate::i18n::t("Turn on the extension in Safari"),
                    crate::i18n::t(
                        "The extension is already in this app. Apple hasn't notarized this build, so Safari needs these steps to allow it.",
                    ),
                );
                let o = o + egui::vec2(0.0, banner_extra);
                let (ink, muted) = (winui::TEXT(), winui::MUTED());
                let mut y = BANNER + 18.0;
                let mut lines_extra = 0.0;
                for (k, step) in STEPS.iter().enumerate() {
                    let step = crate::chrome::keys_in_text(crate::i18n::t(step));
                    winui::text(
                        &p,
                        o.x + 22.0,
                        o.y + y + 12.0,
                        &format!("{}.", k + 1),
                        muted,
                    );
                    let lines = winui::paragraph(
                        &p,
                        o.x + 48.0,
                        o.y + y + 12.0,
                        &step,
                        ink,
                        o.x + W - 18.0,
                        14.0,
                    );
                    // Painted text a screen reader couldn't see before (#1407): the number
                    // and the step as one label over the step's whole line.
                    winui::readable(
                        ui,
                        winui::rect(egui::Rect::from_min_max(
                            egui::pos2(o.x + 22.0, o.y + y),
                            egui::pos2(
                                o.x + W - 18.0,
                                o.y + y + 12.0 + 14.0 * (lines.max(1) as f32 - 1.0) + 4.0,
                            ),
                        )),
                        ("safari", "step", k),
                        &format!("{}. {}", k + 1, step),
                    );
                    let more = 14.0 * (lines.max(1) as f32 - 1.0);
                    y += STEP + more;
                    lines_extra += more;
                }
                // Safari forgets the unsigned setting when it quits.
                let note = winui::readable_paragraph(
                    ui,
                    &p,
                    o.x + 22.0,
                    o.y + y + 14.0,
                    crate::i18n::t(
                        "Safari turns \"Allow unsigned extensions\" off each time it quits: do steps 1 to 6 again after restarting it.",
                    ),
                    muted,
                    o.x + W - 18.0,
                    14.0,
                    ("safari", "note"),
                );
                // NOTE plans two lines for it; a language that wraps it more grows the window.
                lines_extra += 14.0 * (note.max(2) as f32 - 2.0);
                crate::dialogs::grow_px(ui.ctx(), "safari-steps", lines_extra);
                // `o` moved down with the banner, which `h` already counts: the bottom row is
                // placed from the window's own top.
                winui::etched_h(&p, o.x + 16.0, o.y + h - 46.0 - banner_extra, W - 32.0);
                let placed = winui::buttons_to_right(&p, W - 18.0, 8.0, &[("Close", 90.0)], 200.0);
                let close = winui::button(
                    ui,
                    r(o, placed[0].0, h - 36.0 - banner_extra, placed[0].1, 25.0),
                    "Close",
                    ButtonKind::Default,
                    false,
                    None,
                );
                if close.clicked() || winui::enter_pressed(ui) || winui::escape_pressed(ui) {
                    Outcome::Closed
                } else {
                    Outcome::Open
                }
            },
        )
    }
}

/// A step's height when it fits one line, and the note's under them.
const STEP: f32 = 24.0;
const NOTE: f32 = 34.0;

/// The steps, in Safari's own words for its tabs and switches.
const STEPS: [&str; 8] = [
    // i18n: step 1 of turning on the Safari extension
    "Open Safari.",
    // i18n: step 2 of turning on the Safari extension; Cmd is the Command key
    "Open Safari's settings (Cmd+,).",
    // i18n: step 3 of turning on the Safari extension; the quoted tab name is what Safari's settings show in this language: use Apple's own word for it, or keep the English name when unsure
    "Switch to the \"Advanced\" tab (the cogwheels).",
    // i18n: step 4 of turning on the Safari extension; the quoted switch name is what Safari's settings show in this language: use Apple's own words for it, or keep the English name when unsure
    "Turn on \"Show features for web developers\".",
    // i18n: step 5 of turning on the Safari extension; the quoted tab name is what Safari's settings show in this language: use Apple's own word for it, or keep the English name when unsure
    "Switch to the \"Developer\" tab (the screwdriver and spanner).",
    // i18n: step 6 of turning on the Safari extension; the quoted switch name is what Safari's settings show in this language: use Apple's own words for it, or keep the English name when unsure
    "Turn on \"Allow unsigned extensions\".",
    // i18n: step 7 of turning on the Safari extension; the quoted tab name is what Safari's settings show in this language: use Apple's own word for it, or keep the English name when unsure
    "Switch to the \"Extensions\" tab (the puzzle piece).",
    // i18n: step 8 of turning on the Safari extension
    "Turn on \"Tiya Download Manager\" and allow it on all websites.",
];

/// The browsers whose extension reached the app, by Options' names.
fn seen_names() -> Vec<String> {
    tdm_ipc::extension::seen_browsers()
        .into_iter()
        .map(|(b, _)| b)
        .collect()
}

/// Where browser integration's registration stands on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Registration {
    /// The browsers find the native host's manifest, and the helper program it names is there.
    Ready,
    /// A browser's folder (or the registry) has no manifest.
    Missing,
    /// No browser MDM knows was found to register with (Linux and macOS find them by their
    /// folders; Windows registers for every browser at once).
    #[cfg_attr(windows, allow(dead_code))]
    NoBrowser,
    /// A manifest names a helper program that isn't there or can't be run (#253).
    HelperMissing(PathBuf),
    /// The browsers are pointed at a manifest that is gone (Windows' registry), with the copy
    /// that wrote it: one run from inside a zip, whose temporary folder was deleted (#818).
    #[cfg_attr(unix, allow(dead_code))]
    Gone(PathBuf),
    /// Windows (#1688): the computer's entry in the registry's 32-bit view (this key, under
    /// WOW6432Node), which the browsers read before the 64-bit one, leads nowhere or elsewhere
    /// than it (what it leads to): the right entry is never read.
    #[cfg_attr(unix, allow(dead_code))]
    InTheWay(String, tdm_ipc::browsers::Holder),
    /// macOS refused to let MDM read this browser folder ("Operation not permitted", #1218):
    /// its protection of other apps' data. Other systems never say it (their folders don't
    /// refuse that way); an off-screen test copy can, for its screenshots (MDM_TEST_REFUSED).
    Refused(PathBuf),
}

/// Where browser integration's registration stands: the native host's manifests where the
/// browsers look, and the helper they name. It reads the browsers' folders, which can take
/// seconds (#1218): never on the window's thread ([`Status::read`], [`Tester`]).
///
/// Off-screen test copies only: MDM_TEST_SLOW_REGISTRATION=<seconds> makes it take that long
/// first (a folder that doesn't answer), MDM_TEST_REFUSED=<folder> says macOS refused that one.
pub fn registration() -> Registration {
    if crate::offscreen() {
        if let Some(secs) = std::env::var("MDM_TEST_SLOW_REGISTRATION")
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok())
            .filter(|s| s.is_finite() && *s > 0.0)
        {
            tracing::info!(
                "browser integration: a slow read ({secs} s, MDM_TEST_SLOW_REGISTRATION)"
            );
            std::thread::sleep(Duration::from_secs_f64(secs.min(600.0)));
        }
        if let Some(folder) = std::env::var_os("MDM_TEST_REFUSED").filter(|f| !f.is_empty()) {
            return Registration::Refused(PathBuf::from(folder));
        }
    }
    #[cfg(windows)]
    return crate::win32::host_registration();
    #[cfg(unix)]
    return crate::unix::host_registration();
}

/// macOS kept MDM out of a browser's folder ("Operation not permitted", EPERM, #1218, #1173):
/// which browser's (its name in the app; empty when the folder is no browser's MDM knows by
/// name), and the folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refused {
    pub browser: String,
    pub folder: PathBuf,
}

impl Refused {
    /// The folder `folder` refused: its browser named by its place under Application Support.
    fn at(folder: &std::path::Path) -> Refused {
        Refused {
            browser: browser_of_folder(&folder.to_string_lossy())
                .unwrap_or_default()
                .to_owned(),
            folder: folder.to_owned(),
        }
    }
}

/// The browser whose folder `path` is in (under `Library/Application Support/`, as MDM's table
/// names its data and host folders on macOS: `Google/Chrome/NativeMessagingHosts` is Chrome's,
/// `Mozilla/...` Firefox's), None for another folder.
fn browser_of_folder(path: &str) -> Option<&'static str> {
    const SUPPORT: &str = "Library/Application Support/";
    let under = &path[path.rfind(SUPPORT)? + SUPPORT.len()..];
    tdm_ipc::browsers::BROWSERS
        .iter()
        .find(|b| {
            b.mac_data.iter().chain(b.mac_hosts.iter()).any(|d| {
                under
                    .strip_prefix(d)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
        })
        .map(|b| b.name)
}

/// Whether the native host's error `error` (its `--register`, or the window's own) says macOS
/// kept MDM out of a browser's folder: "<folder>: Operation not permitted (os error 1)", the
/// folder under `Library/Application Support/`. Only on macOS (`macos`): elsewhere EPERM means
/// other things, and the error is shown as it is.
fn refused_in(error: &str, macos: bool) -> Option<Refused> {
    const EPERM: &str = ": Operation not permitted (os error 1)";
    if !macos {
        return None;
    }
    // Several folders' errors are joined with "; " (crates/nmhost): the first refused one.
    let at = error.find(EPERM)?;
    let before = &error[..at];
    let head = &before[..before.rfind("/Library/Application Support/")?];
    // The folder starts after the words before it ("TiyaDownloadManager-nmhost: /Users/…"),
    // or the error before it ("…; /Users/…").
    let start = [head.rfind(": "), head.rfind("; ")]
        .into_iter()
        .flatten()
        .max()
        .map_or(0, |s| s + 2);
    Some(Refused::at(std::path::Path::new(before[start..].trim())))
}

/// macOS keeping MDM out of a browser's folder now: the folder it refused to read, else the last
/// Set it up's error, if it says so.
fn refused_now(registration: &Registration) -> Option<Refused> {
    match registration {
        Registration::Refused(folder) => Some(Refused::at(folder)),
        _ => register_error().and_then(|e| refused_in(&e, cfg!(target_os = "macos"))),
    }
}

/// What macOS refusing a folder means, in a line: "macOS keeps MDM out of Google Chrome's folder".
fn refused_line(refused: &Refused) -> String {
    if refused.browser.is_empty() {
        // i18n: a check of Test browser integration, and the browser extension's window (macOS): macOS refused to let MDM read or write a browser's folder (where the browser finds MDM's helper)
        crate::i18n::t("macOS keeps Tiya Download Manager out of a browser's folder.").to_owned()
    } else {
        crate::i18n::fmt(
            // i18n: a check of Test browser integration, and the browser extension's window (macOS): macOS refused to let MDM read or write {browser}'s folder (where the browser finds MDM's helper); {browser} is a browser's name
            crate::i18n::t("macOS keeps Tiya Download Manager out of {browser}'s folder."),
            &[("browser", &refused.browser)],
        )
    }
}

/// What to do about it, in Apple's words for its settings (System Settings → Privacy & Security
/// → Full Disk Access: "Allow apps to access all files on a user's Mac, including data from other
/// apps", Apple's Platform Support guide; the prompt macOS shows is "… would like to access data
/// from other apps").
fn refused_how() -> &'static str {
    // i18n: under "macOS keeps Mister Download Manager out of …'s folder" (Test browser integration, the browser extension's window): how to allow it. The quoted words and System Settings → Privacy & Security → Full Disk Access are macOS's own: use Apple's words in this language, or keep the English ones when unsure
    crate::i18n::t(
        "If macOS asks whether it may access data from other apps, allow it. Or turn on Tiya Download Manager in System Settings → Privacy & Security → Full Disk Access. Then press Set it up.",
    )
}

/// Why the last registration failed (at a start, or Set it up's), in the native host's words;
/// None once one succeeded.
static REGISTER_ERROR: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Why the last registration failed, if it did (Test browser integration says it).
fn register_error() -> Option<String> {
    REGISTER_ERROR.lock().ok().and_then(|e| e.clone())
}

/// Note how a registration went: logged, and its failure kept for Test browser integration.
pub(crate) fn registered_as(result: &Result<String, String>) {
    match result {
        Ok(said) => tracing::info!("browser integration set up: {said}"),
        Err(e) => tracing::warn!("browser integration not set up: {e}"),
    }
    if let Ok(mut last) = REGISTER_ERROR.lock() {
        *last = result.as_ref().err().cloned();
    }
}

/// The native host `host` run with `arg` (`--register`, `--repair`), waiting up to `limit`:
/// what it says it did, or why it failed.
pub(crate) fn run_host(
    host: &std::path::Path,
    arg: &str,
    limit: Duration,
) -> Result<String, String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut cmd = Command::new(host);
    cmd.arg(arg)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    crate::win32::no_console(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("{}: {e}", host.display()))?;
    let status = crate::launch::wait_within(&mut child, limit);
    // A few lines at most: they fit the pipes, so the helper never waits on them.
    let mut said = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut said);
    }
    if let Some(mut err) = child.stderr.take() {
        said.push('\n');
        let _ = err.read_to_string(&mut said);
    }
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    match status {
        Some(s) if s.success() => Ok(said),
        Some(s) => Err(format!("{} {arg}: {s}: {said}", host.display())),
        None => Err(format!("{} {arg}: no answer in {limit:?}", host.display())),
    }
}

/// This copy runs from a folder that is deleted later (#818): an archive run without extracting
/// it first (WinRAR, 7-Zip and Windows Explorer extract it to a temporary folder, deleted once it
/// quits), or anything under the temporary folder. It registers nothing with the browsers, which
/// would be left with a helper that is gone. Linux's AppImage counts by where the AppImage is:
/// its mount is always under /tmp, and its helper is registered from a copy outside it.
pub fn temporary_copy() -> bool {
    static TEMPORARY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TEMPORARY.get_or_init(|| {
        let image = std::env::var_os("APPIMAGE").filter(|i| cfg!(unix) && !i.is_empty());
        let program = image
            .map(PathBuf::from)
            .or_else(|| std::env::current_exe().ok());
        program.is_some_and(|p| tdm_ipc::browsers::in_temporary_folder(&p))
    })
}

/// An off-screen test copy, whose browsers are the person's: it repairs nothing of theirs and
/// starts none of their helpers, unless a test registry stands in for the real one (#1688,
/// `tdm_ipc::browsers::test_registry`: Windows only).
fn test_copy() -> bool {
    crate::offscreen() && !(cfg!(windows) && tdm_ipc::browsers::test_registry().is_some())
}

/// At each start, on a thread of its own (not in a portable copy, which registers nothing, nor an
/// off-screen test run, whose browsers are the person's): a browser's registration that leads
/// nowhere is repaired for this copy, one that works is left alone, whichever copy it names
/// (#818). Linux and macOS, which have no installer step, also register with a browser that has
/// none yet.
pub fn repair_at_start() {
    if tdm_ipc::portable_dir().is_some() || test_copy() {
        return;
    }
    if temporary_copy() {
        tracing::warn!(
            "browser integration: not set up, this copy runs from a temporary folder ({}), \
             deleted once it quits: extract it to a folder of its own",
            std::env::current_exe().unwrap_or_default().display()
        );
        return;
    }
    #[cfg(windows)]
    crate::win32::repair_browsers();
    #[cfg(unix)]
    crate::unix::register_browsers();
}

/// Set it up's runs finished so far: a window that shows the checks reads them again when this
/// changes ([`set_up_finished`]).
static SET_UP_DONE: AtomicU64 = AtomicU64::new(0);
/// A Set it up is running (a second press waits for it).
static SETTING_UP: AtomicBool = AtomicBool::new(false);
/// How long the native host's `--register` has (it writes a few files, or registry keys).
pub(crate) const SET_UP_LIMIT: Duration = Duration::from_secs(20);

/// Register it now, for a copy installed without it (the setup's box unticked), or to take the
/// browsers back from another copy: the native host's own `--register`, for this user, on a
/// thread of its own (a program waited for on the window's thread freezes it for as long as the
/// program takes, #222). The window repaints when it's done, and [`set_up_finished`] tells the
/// checks to read the result, and why it failed if it did.
pub fn set_up(ctx: &egui::Context) {
    if SETTING_UP.swap(true, Ordering::AcqRel) {
        return;
    }
    let ctx = ctx.clone();
    let started = std::thread::Builder::new()
        .name("set-up".into())
        .spawn(move || {
            #[cfg(unix)]
            crate::unix::register_browsers_now(SET_UP_LIMIT, "--register");
            #[cfg(windows)]
            registered_as(
                &std::env::current_exe()
                    .map_err(|e| e.to_string())
                    .and_then(|exe| {
                        let tdm = exe.with_file_name("TiyaDownloadManager-nmhost.exe");
                        let host = if tdm.is_file() {
                            tdm
                        } else {
                            exe.with_file_name("TiyaDownloadManager-nmhost.exe")
                        };
                        run_host(&host, "--register", SET_UP_LIMIT)
                    }),
            );
            SETTING_UP.store(false, Ordering::Release);
            SET_UP_DONE.fetch_add(1, Ordering::AcqRel);
            ctx.request_repaint();
        });
    if started.is_err() {
        SETTING_UP.store(false, Ordering::Release);
    }
}

/// Set it up's runs finished so far: a window that shows where it stands reads it again when
/// this changes (its read's key).
pub fn set_up_runs() -> u64 {
    SET_UP_DONE.load(Ordering::Acquire)
}

/// One line of Options → General → Test browser integration: what was checked, whether it
/// holds, and the help page's section when it doesn't.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub ok: bool,
    pub text: String,
    pub why: Option<&'static str>,
    /// A path the check names, on a line of its own under it: shortened in the middle when it
    /// doesn't fit, whole on hover.
    pub detail: Option<String>,
    /// What to do about it, a paragraph under it (macOS's refusal, #1218).
    pub how: Option<String>,
    /// The browser whose extension connected, as it named itself: its logo before the line
    /// (#2008). None for the other checks, and for an extension that gave no name.
    pub browser: Option<String>,
}

/// Test browser integration's checks, read beside the window (#1218): the browsers' folders can
/// take seconds to answer. Read when it opens, and again once a Set it up finished; the window
/// shows the last ones meanwhile, and "Checking..." before the first.
pub struct Tester {
    asked: crate::launch::Asked<(u64, bool), Vec<Check>>,
    /// Options' "Advanced browser integration" as the window opened (the first check).
    advanced: bool,
    /// What reads them ([`checks`]; a test's slow one).
    read: fn(bool) -> Vec<Check>,
}

impl Tester {
    pub fn new(advanced: bool) -> Self {
        Tester {
            asked: crate::launch::Asked::default(),
            advanced,
            read: checks,
        }
    }

    /// The checks, never waiting for the disk (only for the very first read, at most
    /// [`FIRST_WAIT`]); None before the first answer. `repaint` is woken when they come.
    pub fn checks(&self, repaint: Option<&egui::Context>) -> Option<Vec<Check>> {
        let read = self.read;
        self.asked.get_or_last(
            &(set_up_runs(), self.advanced),
            Duration::MAX,
            FIRST_WAIT,
            repaint,
            move |&(_, advanced)| read(advanced),
        )
    }
}

/// The checks in the order a connection needs them, with Options' "Advanced browser
/// integration" `advanced`; the first failing one is what to fix. It reads the browsers'
/// folders: never on the window's thread ([`Tester`]).
pub fn checks(advanced: bool) -> Vec<Check> {
    let check = |ok: bool, text: &str, why: Option<&'static str>| Check {
        ok,
        text: crate::i18n::t(text).to_owned(),
        why: (!ok).then_some(why).flatten(),
        detail: None,
        how: None,
        browser: None,
    };
    let mut out = vec![
        check(
            advanced,
            // i18n: a check of Test browser integration (Options → General)
            "Advanced browser integration is on",
            Some("options"),
        ),
        check(
            tdm_ipc::portable_dir().is_none(),
            // i18n: a check of Test browser integration: a portable copy can't be connected
            "This is the installed copy, not a portable one",
            Some("not-installed"),
        ),
    ];
    if temporary_copy() {
        out.push(check(
            false,
            // i18n: a check of Test browser integration: MDM was started from inside a zip (or from the temporary folder), which is deleted after it quits, so it can't be connected to the browsers
            "This copy runs from a temporary folder that will be deleted",
            Some("not-installed"),
        ));
    }
    let registration = registration();
    out.push(match &registration {
        Registration::Ready | Registration::Missing => check(
            registration == Registration::Ready,
            // i18n: a check of Test browser integration: the browsers find MDM's helper program
            "The browsers can find Tiya Download Manager",
            Some("not-installed"),
        ),
        Registration::NoBrowser => check(
            false,
            // i18n: a check of Test browser integration (Linux, macOS): MDM found no browser it can connect to (one installed as a Flatpak isn't found)
            "No browser TDM can connect to was found",
            Some("not-installed"),
        ),
        Registration::HelperMissing(path) => {
            tracing::warn!("browser integration: {} is missing", path.display());
            check(
                false,
                // i18n: a check of Test browser integration: the browsers are set up, but the small helper program they start (TiyaDownloadManager-nmhost) is gone
                "The helper program the browsers start is missing",
                Some("not-installed"),
            )
        }
        Registration::Gone(manifest) => {
            tracing::warn!("browser integration: {} is gone", manifest.display());
            let folder = manifest.parent().unwrap_or(manifest);
            Check {
                ok: false,
                // i18n: a check of Test browser integration: the browsers are pointed at a copy of MDM that was deleted (often one started from inside a zip); that copy's folder shows on the line under it
                text: crate::i18n::t("The browsers are set up for a copy that is gone:").to_owned(),
                why: Some("not-installed"),
                detail: Some(folder.display().to_string()),
                how: None,
                browser: None,
            }
        }
        Registration::InTheWay(entry, read) => {
            use tdm_ipc::browsers::Holder;
            let (Holder::Alive(leads) | Holder::ManifestGone(leads) | Holder::ProgramGone(leads)) =
                read;
            Check {
                ok: false,
                // i18n: a check of Test browser integration (Windows), one short line: an older registry entry for MDM's helper is in the way of the right one; the entry and where it leads show on the line under it
                text: crate::i18n::t("An older registry entry is in the way:").to_owned(),
                why: Some("not-installed"),
                detail: Some(format!("{entry} → {}", leads.display())),
                how: Some(
                    // i18n: under "An older registry entry is in the way" (Test browser integration, Windows): the entry is in the part of the registry 32-bit programs use, which the browsers read before the right entry; it leads to another copy of MDM or to one that was deleted; then what the Set it up button does about it
                    crate::i18n::t(
                        "The browsers read it before the right one, and it leads to another copy of Tiya Download Manager or to one that is gone. Set it up gives your account an entry of its own, which the browsers read first.",
                    )
                    .to_owned(),
                ),
                browser: None,
            }
        }
        Registration::Refused(folder) => {
            tracing::warn!(
                "browser integration: macOS refused {} (Operation not permitted)",
                folder.display()
            );
            refused_check(&Refused::at(folder))
        }
    });
    let error = (registration != Registration::Ready)
        .then(register_error)
        .flatten();
    // Setting it up was refused by macOS (#1173): said what it means, once (not again when the
    // read was refused already).
    let refused = error
        .as_deref()
        .and_then(|e| refused_in(e, cfg!(target_os = "macos")));
    if let Some(refused) = refused {
        if !matches!(registration, Registration::Refused(_)) {
            out.push(refused_check(&refused));
        }
    } else if let Some(error) = error {
        out.push(Check {
            ok: false,
            text: crate::i18n::fmt(
                // i18n: a check of Test browser integration: setting it up failed; {error} is the system's own message, in English
                crate::i18n::t("Setting it up failed: {error}"),
                &[("error", &error)],
            ),
            why: Some("not-installed"),
            detail: None,
            how: None,
            browser: None,
        });
    }
    #[cfg(windows)]
    if registration == Registration::Ready && !test_copy() {
        out.extend(chromium_check());
    }
    let seen = tdm_ipc::extension::seen_browsers();
    if seen.is_empty() {
        out.push(check(
            false,
            // i18n: a check of Test browser integration: no browser's extension has reached MDM
            "No browser's extension has connected yet",
            None,
        ));
    }
    for (browser, version) in seen {
        // Its logo before the line (a globe for one that gave no name, or one MDM has no logo
        // for).
        let logo = Some(browser.clone());
        let name = if browser.is_empty() {
            crate::i18n::t("Your browser").to_owned()
        } else {
            browser
        };
        let text = if version.is_empty() {
            crate::i18n::fmt(
                // i18n: a check of Test browser integration: {browser} is a browser's name
                crate::i18n::t("{browser}: the extension connected"),
                &[("browser", &name)],
            )
        } else {
            crate::i18n::fmt(
                // i18n: a check of Test browser integration: {browser} is a browser's name, {version} the extension's version number
                crate::i18n::t("{browser}: the extension {version} connected"),
                &[("browser", &name), ("version", &version)],
            )
        };
        out.push(Check {
            ok: true,
            text,
            why: None,
            detail: None,
            how: None,
            browser: logo,
        });
    }
    out
}

/// Windows: whether Chrome and Edge can start the helper program (#3620), found by starting it
/// the way they do; None when no Chromium browser has a registration to try.
#[cfg(windows)]
fn chromium_check() -> Option<Check> {
    /// The helper answers within milliseconds; a slow disk or a scan of it takes longer.
    const LIMIT: Duration = Duration::from_secs(10);
    let program = crate::win32::chromium_host()?;
    let origin = format!(
        "chrome-extension://{}/",
        tdm_ipc::extension::chromium_ids().first()?
    );
    let comspec = std::env::var_os("ComSpec");
    let tried = crate::win32::try_host_as_chromium(comspec.as_deref(), &program, &origin, LIMIT);
    if let Err(e) = &tried {
        tracing::warn!(
            "browser integration: {} doesn't start as Chrome and Edge start it: {e}",
            program.display()
        );
    }
    Some(chromium_line(
        tried,
        comspec.as_deref(),
        &crate::win32::command_prompt(),
    ))
}

/// [`chromium_check`]'s line for how the helper started (`tried`), with the ComSpec variable
/// `comspec` on a computer whose Command Prompt is `prompt`.
#[cfg(windows)]
fn chromium_line(
    tried: Result<(), String>,
    comspec: Option<&std::ffi::OsStr>,
    prompt: &std::path::Path,
) -> Check {
    let error = match tried {
        Ok(()) => {
            return Check {
                ok: true,
                // i18n: a check of Test browser integration (Windows): Chrome and Edge can start MDM's small helper program (TiyaDownloadManager-nmhost)
                text: crate::i18n::t("Chrome and Edge can start the helper program").to_owned(),
                why: None,
                detail: None,
                how: None,
                browser: None,
            };
        }
        Err(e) => e,
    };
    let prompt = prompt.to_string_lossy();
    let is_prompt = comspec.is_some_and(|c| {
        let c = c.to_string_lossy();
        c.trim_matches('"').eq_ignore_ascii_case(&prompt)
    });
    let how = if is_prompt {
        // i18n: under "Chrome and Edge can't start the helper program" (Test browser integration, Windows). Command Prompt is Windows' own program: use Windows' name for it in this language
        crate::i18n::t(
            "Chrome and Edge start it through Windows' Command Prompt; Firefox doesn't need it. Security software or a policy can stop that: allow TiyaDownloadManager-nmhost.exe there, then restart the browser.",
        )
        .to_owned()
    } else {
        crate::i18n::fmt(
            // i18n: under "Chrome and Edge can't start the helper program" (Test browser integration, Windows): the environment variable ComSpec names another program than Windows' Command Prompt; {path} is what it should be. Command Prompt is Windows' own program: use Windows' name for it in this language
            crate::i18n::t(
                "Chrome and Edge start it through Windows' Command Prompt, which the environment variable ComSpec names. Set ComSpec to {path}, then sign out of Windows and in again.",
            ),
            &[("path", &prompt)],
        )
    };
    Check {
        ok: false,
        // i18n: a check of Test browser integration (Windows): Chrome and Edge can't start MDM's small helper program (TiyaDownloadManager-nmhost); what happened shows on the line under it
        text: crate::i18n::t("Chrome and Edge can't start the helper program").to_owned(),
        why: Some("host-failed"),
        // One short line: what ComSpec says when that is what's wrong (the log has the error).
        detail: Some(match comspec.filter(|c| !c.is_empty()) {
            Some(c) if !is_prompt => format!("ComSpec = {}", c.to_string_lossy()),
            _ => error,
        }),
        how: Some(how),
        browser: None,
    }
}

/// Test browser integration's line for a folder macOS refused: what it means, the folder, what
/// to do (Set it up is offered, as for every registration that failed).
fn refused_check(refused: &Refused) -> Check {
    Check {
        ok: false,
        text: refused_line(refused),
        why: Some("not-installed"),
        detail: Some(refused.folder.display().to_string()),
        how: Some(refused_how().to_owned()),
        browser: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #3620: the helper started as Chrome and Edge start it, through ComSpec's program and two
    /// named pipes. A start script stands in for it: one that answers, one that ends first, one
    /// that prints words, one that never answers; then ComSpec itself wrong.
    #[cfg(windows)]
    #[test]
    fn the_helper_is_started_as_chrome_starts_it() {
        let dir = std::env::temp_dir().join(format!("mdm host & try-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("answer.bin"), b"\x02\0\0\0{}").unwrap();
        let script = |name: &str, body: &str| {
            let at = dir.join(format!("{name}.cmd"));
            std::fs::write(&at, format!("@echo off\r\n{body}\r\n")).unwrap();
            at
        };
        let answers = script("answers", "type answer.bin");
        let ends = script("ends", "exit 3");
        let words = script("words", "echo Welcome to this computer");
        // Takes the question and says nothing: it ends once its input closes.
        let silent = script(
            "silent",
            ":again\r\nset /p line=\r\nif not errorlevel 1 goto again",
        );
        let prompt = crate::win32::command_prompt();
        let started = |comspec: Option<&str>, program: &std::path::Path, secs| {
            crate::win32::try_host_as_chromium(
                comspec.map(std::ffi::OsStr::new),
                program,
                "chrome-extension://oogbclbbninliongijffeeggalppliok/",
                Duration::from_secs(secs),
            )
        };
        let windows = prompt.to_str().unwrap();
        assert_eq!(started(Some(windows), &answers, 30), Ok(()));
        let failed = |comspec, program: &std::path::Path, secs, says: &str| {
            let said = started(comspec, program, secs).unwrap_err();
            assert!(said.contains(says), "{said:?} doesn't say {says:?}");
        };
        failed(
            Some(windows),
            &ends,
            30,
            "ended without an answer (exit code: 3)",
        );
        failed(
            Some(windows),
            &words,
            30,
            "not an answer: Welcome to this computer",
        );
        failed(Some(windows), &silent, 1, "no answer in 1 s");
        failed(Some(windows), &dir.join("gone.exe"), 30, "exit code: 1");
        failed(None, &answers, 30, "ComSpec is not set");
        failed(Some(""), &answers, 30, "ComSpec is not set");
        failed(Some(r"C:\gone\cmd.exe"), &answers, 30, r"C:\gone\cmd.exe: ");
        failed(Some(&format!("{windows};")), &answers, 30, "cmd.exe;: ");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// #3620: what Test browser integration says of it: ComSpec named when it isn't Windows'
    /// Command Prompt, with what it should be; else what can stop Command Prompt.
    #[cfg(windows)]
    #[test]
    fn the_helpers_line_says_what_to_do() {
        let prompt = std::path::Path::new(r"C:\Windows\System32\cmd.exe");
        let line = |tried: Result<(), &str>, comspec: Option<&str>| {
            let tried = tried.map_err(str::to_owned);
            chromium_line(tried, comspec.map(std::ffi::OsStr::new), prompt)
        };
        let fine = line(Ok(()), Some(r"C:\Tools\shell.exe"));
        assert!(fine.ok && fine.how.is_none(), "{fine:?}");
        for theirs in [
            r"C:\Windows\system32\cmd.exe",
            r#""C:\WINDOWS\System32\cmd.exe""#,
        ] {
            let c = line(Err("exit code: 1"), Some(theirs));
            assert_eq!(c.why, Some("host-failed"));
            assert_eq!(c.detail.as_deref(), Some("exit code: 1"));
            assert!(
                c.how.as_ref().unwrap().contains("Security software"),
                "{c:?}"
            );
        }
        for wrong in [None, Some(""), Some(r"C:\Windows\System32\cmd.exe;")] {
            let c = line(Err("not found"), wrong);
            let said = match wrong {
                Some(w) if !w.is_empty() => format!("ComSpec = {w}"),
                _ => "not found".to_owned(),
            };
            assert_eq!(c.detail, Some(said));
            let how = c.how.as_ref().unwrap();
            assert!(
                how.contains(r"Set ComSpec to C:\Windows\System32\cmd.exe,"),
                "{c:?}"
            );
        }
    }

    /// macOS before 14 doesn't offer Safari: its extension, built for macOS 14, never loads there
    /// (#2735, seen on macOS 12.7.6).
    #[test]
    fn safari_is_offered_only_from_macos_14() {
        for (version, loads) in [
            (Some("12.7.6"), false),
            (Some("13.6"), false),
            (Some("10.16"), false),
            (Some("14.0"), true),
            (Some("15.1"), true),
            (Some("26.0"), true),
            (Some(" 14\n"), true),
            (Some(""), true),
            (None, true),
        ] {
            assert_eq!(safari_extension_loads(version), loads, "macOS {version:?}");
        }
    }

    /// [`worth_asking`] offers the add-on on Windows 7 and 8.1 too, so the add-on must take their
    /// last browsers, Chrome 109 and Firefox ESR 115 (#2733). Raising either minimum needs the
    /// Windows 7 build's gate back (#2792), or that first start offers what leads nowhere.
    #[test]
    fn the_add_on_takes_windows_7s_last_browsers() {
        let read_min = |manifest: &str, at: &[&str]| -> u32 {
            let manifest: serde_json::Value = serde_json::from_str(manifest).unwrap();
            let value = at.iter().fold(&manifest, |v, key| &v[*key]);
            let text = value.as_str().unwrap();
            text.split('.').next().unwrap().parse().unwrap()
        };
        let chrome = read_min(
            include_str!("../../../extension/manifest.json"),
            &["minimum_chrome_version"],
        );
        let firefox = read_min(
            include_str!("../../../extension/manifest.firefox.json"),
            &["browser_specific_settings", "gecko", "strict_min_version"],
        );
        assert!(chrome <= 109, "Chrome {chrome}: Windows 7's last is 109");
        assert!(
            firefox <= 115,
            "Firefox {firefox}: Windows 7's last is ESR 115"
        );
    }

    /// #41: Helium says it is Chrome; Zen gives its own name; each row reads its own status.
    #[test]
    fn rows_match_the_names_browsers_report() {
        let seen = vec!["Google Chrome".to_owned(), "Zen Browser".to_owned()];
        assert!(is_seen(&seen, "Helium") && is_seen(&seen, "Google Chrome"));
        assert!(is_seen(&seen, "Zen Browser"));
        assert!(!is_seen(&seen, "Mozilla Firefox") && !is_seen(&seen, "Brave"));
        assert!(is_seen(&["Brave Browser".to_owned()], "Brave"));
    }

    /// Safari's steps: a sentence each, all there, and Safari is named as the native host and
    /// Options name it (the row reads its status by that name).
    #[test]
    fn safari_steps_are_complete() {
        assert_eq!(STEPS.len(), 8);
        assert!(STEPS.iter().all(|s| s.ends_with('.')));
        assert!(is_seen(&[SAFARI.to_owned()], SAFARI));
        assert_eq!(SAFARI, "Apple Safari");
        assert!(
            tdm_ipc::capture::browser_of(
                "Mozilla/5.0 (Macintosh) AppleWebKit/605.1.15 Version/18.0 Safari/605.1.15"
            ) == SAFARI
        );
    }

    /// Firefox's family gets the tutorial, whatever the store has.
    #[test]
    fn gecko_rows_are_firefoxs_family() {
        for b in [
            "Mozilla Firefox",
            "Zen Browser",
            "LibreWolf",
            "Floorp",
            "Waterfox",
        ] {
            assert!(is_gecko(b), "{b}");
        }
        for b in ["Google Chrome", "Helium", "Brave", "Your browser", ""] {
            assert!(!is_gecko(b), "{b}");
        }
    }

    /// Long enough for anything a test waits for to come on the slowest runner: a deadlock
    /// breaker, never a time any check is about.
    const STUCK: Duration = Duration::from_secs(30);
    /// How long the fake slow reads take: far longer than a frame may.
    const SLOW: Duration = Duration::from_millis(1500);

    fn slow_status() -> Status {
        std::thread::sleep(SLOW);
        Status {
            connected: true,
            seen: vec!["Google Chrome".into()],
            registered: true,
            manifest_issues: Vec::new(),
            extension_files_ok: true,
            app_running: true,
            refused: None,
        }
    }

    #[test]
    fn browser_extensions_pages_and_install_urls_match_family() {
        assert_eq!(browser_extensions_page("Google Chrome"), "chrome://extensions");
        assert_eq!(browser_extensions_page("Microsoft Edge"), "edge://extensions");
        assert_eq!(browser_extensions_page("Brave"), "brave://extensions");
        assert_eq!(browser_extensions_page("Opera"), "opera://extensions");
        assert_eq!(browser_extensions_page("Vivaldi"), "vivaldi://extensions");
        assert_eq!(browser_extensions_page("Mozilla Firefox"), "about:addons");
        assert_eq!(browser_extensions_page("Zen Browser"), "about:addons");
        let (chrome_url, chrome_store) = install_url_for("Google Chrome");
        assert_eq!(chrome_store, tdm_ipc::extension::store_page().is_some());
        if !chrome_store {
            assert_eq!(chrome_url, "chrome://extensions");
        }
        let (ff_url, ff_store) = install_url_for("Mozilla Firefox");
        assert_eq!(ff_store, tdm_ipc::extension::firefox_page().is_some());
        if !ff_store {
            assert_eq!(ff_url, "about:addons");
        }
    }

    #[test]
    fn browser_states_reflect_real_connection_and_host_status() {
        let fake_exe = PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe");
        let mut wizard = Extension::with_reader(
            vec![("Google Chrome".into(), Some(fake_exe.clone()))],
            slow_status,
        );
        let unregistered = Status {
            registered: false,
            ..Status::default()
        };
        assert_eq!(
            wizard.browser_state("Google Chrome", Some(&fake_exe), &unregistered),
            InstallState::BrowserDetected
        );
        let registered_waiting = Status {
            registered: true,
            ..Status::default()
        };
        assert_eq!(
            wizard.browser_state("Google Chrome", Some(&fake_exe), &registered_waiting),
            InstallState::NotInstalled
        );
        wizard.opened.insert("Google Chrome".into());
        assert_eq!(
            wizard.browser_state("Google Chrome", Some(&fake_exe), &registered_waiting),
            InstallState::WaitingForUser
        );
        let connected_no_host = Status {
            connected: true,
            seen: vec!["Google Chrome".into()],
            registered: false,
            ..Status::default()
        };
        assert_eq!(
            wizard.browser_state("Google Chrome", Some(&fake_exe), &connected_no_host),
            InstallState::ExtensionInstalled
        );
        let fully_connected = Status {
            connected: true,
            seen: vec!["Google Chrome".into()],
            registered: true,
            ..Status::default()
        };
        assert_eq!(
            wizard.browser_state("Google Chrome", Some(&fake_exe), &fully_connected),
            InstallState::NativeHostConnected
        );
        assert_eq!(
            wizard.browser_state("", None, &fully_connected),
            InstallState::NotDetected
        );
    }

    /// #1218: the extension's window never waits for a slow read: before the first answer it
    /// says "Checking..." (None) after a short wait at most, then shows the answer, and keeps
    /// showing it at once while the next read (a second later) is under way.
    #[test]
    fn the_window_never_waits_for_a_slow_read() {
        let mut window = Extension::with_reader(vec![], slow_status);
        let start = std::time::Instant::now();
        assert_eq!(window.follow(None), None);
        assert!(start.elapsed() < SLOW / 2, "{:?}", start.elapsed());
        let start = std::time::Instant::now();
        loop {
            let frame = std::time::Instant::now();
            let shown = window.follow(None).cloned();
            assert!(
                frame.elapsed() < SLOW / 2,
                "a frame waited {:?}",
                frame.elapsed()
            );
            if let Some(shown) = shown {
                assert!(shown.connected && shown.registered);
                break;
            }
            assert!(start.elapsed() < STUCK, "never came");
            std::thread::sleep(Duration::from_millis(10));
        }
        // Over the next reads (each a second after the last came, each 1.5 s long): every
        // frame at once, the last answer shown throughout.
        let start = std::time::Instant::now();
        while start.elapsed() < LOOK_EVERY + SLOW * 2 {
            let frame = std::time::Instant::now();
            assert!(window.follow(None).is_some_and(|s| s.connected));
            assert!(
                frame.elapsed() < SLOW / 2,
                "a frame waited {:?}",
                frame.elapsed()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn slow_checks(advanced: bool) -> Vec<Check> {
        std::thread::sleep(SLOW);
        vec![Check {
            ok: advanced,
            text: "checked".into(),
            why: None,
            detail: None,
            how: None,
            browser: None,
        }]
    }

    /// #1218: Test browser integration's checks, the same way: "Checking..." (None) at once,
    /// then the checks.
    #[test]
    fn test_browser_integration_never_waits_for_a_slow_read() {
        let tester = Tester {
            asked: crate::launch::Asked::default(),
            advanced: true,
            read: slow_checks,
        };
        let start = std::time::Instant::now();
        assert_eq!(tester.checks(None), None);
        assert!(start.elapsed() < SLOW / 2, "{:?}", start.elapsed());
        let start = std::time::Instant::now();
        let checks = loop {
            let frame = std::time::Instant::now();
            let checks = tester.checks(None);
            assert!(
                frame.elapsed() < SLOW / 2,
                "a frame waited {:?}",
                frame.elapsed()
            );
            if let Some(checks) = checks {
                break checks;
            }
            assert!(start.elapsed() < STUCK, "never came");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(checks.len() == 1 && checks[0].ok);
    }

    /// #1218, #1173: the native host's error for a folder macOS refused names its browser and
    /// the folder; other errors, other folders and other systems keep the error as it is.
    #[test]
    fn a_folder_macos_refused_is_named_with_its_browser() {
        let chrome = "/Users/a b/Library/Application Support/Google/Chrome/NativeMessagingHosts";
        let error = format!(
            "/Applications/Mister Download Manager.app/Contents/MacOS/TiyaDownloadManager-nmhost \
             --repair: exit status: 1: registered com.tiyadownloadmanager.host in /Users/a b/\
             Library/Application Support/Vivaldi/NativeMessagingHosts TiyaDownloadManager-nmhost: \
             {chrome}: Operation not permitted (os error 1)"
        );
        let refused = refused_in(&error, true).unwrap();
        assert_eq!(refused.browser, "Google Chrome");
        assert_eq!(refused.folder, PathBuf::from(chrome));
        // Not on Linux or Windows, where EPERM means other things.
        assert_eq!(refused_in(&error, false), None);
        // Another error: shown as it is ("Setting it up failed: …").
        assert_eq!(
            refused_in(
                &error.replace(
                    "Operation not permitted (os error 1)",
                    "Permission denied (os error 13)"
                ),
                true
            ),
            None
        );
        // Several folders: the refused one, after another's error.
        let two = "x: /Users/a/Library/Application Support/Zen/NativeMessagingHosts: Permission \
             denied (os error 13); /Users/a/Library/Application Support/Mozilla/\
             NativeMessagingHosts: Operation not permitted (os error 1)";
        let refused = refused_in(two, true).unwrap();
        assert_eq!(refused.browser, "Mozilla Firefox");
        assert_eq!(
            refused.folder,
            PathBuf::from("/Users/a/Library/Application Support/Mozilla/NativeMessagingHosts")
        );
        // A folder outside Application Support: not a browser's.
        assert_eq!(
            refused_in("/tmp/x: Operation not permitted (os error 1)", true),
            None
        );
    }

    /// The browser of a folder, by MDM's table: each of Chrome's channels has a folder of its
    /// own, all Chrome's; Brave's hosts folder is Chrome's; another folder is none.
    #[test]
    fn folders_name_their_browser() {
        let at = |d: &str| browser_of_folder(&format!("/Users/a/Library/Application Support/{d}"));
        assert_eq!(
            at("Google/Chrome/NativeMessagingHosts"),
            Some("Google Chrome")
        );
        assert_eq!(
            at("Google/Chrome Beta/NativeMessagingHosts"),
            Some("Google Chrome")
        );
        assert_eq!(at("Microsoft Edge"), Some("Microsoft Edge"));
        assert_eq!(at("BraveSoftware/Brave-Browser/x"), Some("Brave"));
        assert_eq!(at("Mozilla/NativeMessagingHosts"), Some("Mozilla Firefox"));
        assert_eq!(at("Google/ChromeX/NativeMessagingHosts"), None);
        assert_eq!(at("Something Else/NativeMessagingHosts"), None);
        assert_eq!(browser_of_folder("/home/a/.config/google-chrome"), None);
    }

    /// What macOS's refusal says, in English: the browser named, Apple's setting, the fix.
    #[test]
    fn the_refusal_says_what_to_do() {
        let chrome = Refused::at(std::path::Path::new(
            "/Users/a/Library/Application Support/Google/Chrome/NativeMessagingHosts",
        ));
        let line = refused_line(&chrome);
        let unknown = refused_line(&Refused::default());
        println!("{line}\n{unknown}\n{}", refused_how());
        assert_eq!(
            line,
            "macOS keeps Tiya Download Manager out of Google Chrome's folder."
        );
        assert_eq!(
            unknown,
            "macOS keeps Tiya Download Manager out of a browser's folder."
        );
        assert!(refused_how().contains("Privacy & Security → Full Disk Access"));
        let check = refused_check(&chrome);
        assert!(!check.ok && check.why == Some("not-installed") && check.how.is_some());
        assert_eq!(
            check.detail.as_deref(),
            Some(chrome.folder.to_str().unwrap())
        );
    }
}
