//! Software updates. The "update is ready" bar is waraq-update-notice's (the Waraq Hub installs);
//! Help ▸ Check for Updates asks the Hub, or shows waraq-update's dialog, fed by waraqapps.com, on
//! the app's [`DialogHost`](waraq_ui::dialog::DialogHost).

use crate::EffectwaraqApp;

#[cfg(not(target_arch = "wasm32"))]
use waraq_ui::dialog::DialogResult;
#[cfg(not(target_arch = "wasm32"))]
use waraq_update::stack_dialogs::{CheckChoice, UpdateCheckDialog};
#[cfg(not(target_arch = "wasm32"))]
use waraq_update::updater::{Action, Status, Updater};
#[cfg(not(target_arch = "wasm32"))]
use waraq_update_notice::ui::{BarAction, Lang, UpdateBar};

#[cfg(not(target_arch = "wasm32"))]
fn notice_config() -> waraq_update_notice::Config {
    waraq_update_notice::Config::new("effect", env!("CARGO_PKG_VERSION"))
}

/// Hand a staged update to the Waraq Hub before the window is made. `true`: the program exits now.
#[cfg(not(target_arch = "wasm32"))]
pub fn restart_into_staged_update() -> bool {
    waraq_update_notice::restart_into_staged_update(&notice_config())
}

/// What waraqapps.com offers, as the release the update dialog shows. It carries no files: the Hub
/// installs them.
#[cfg(not(target_arch = "wasm32"))]
fn site_check() -> Result<Option<waraq_update::Release>, waraq_update::CheckError> {
    let cfg = notice_config();
    let found = waraq_update_notice::ask_now(&cfg).map_err(waraq_update::CheckError::Failed)?;
    Ok(found.map(|u| waraq_update::Release {
        tag: format!("v{}", u.version),
        version: waraq_update::parse_version(&u.version),
        name: format!("EffectWaraq v{}", u.version),
        html_url: waraq_update_notice::update_page(&cfg),
        notes: u.notes,
        ..Default::default()
    }))
}

pub(crate) struct Runtime {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) updater: Updater,
    #[cfg(not(target_arch = "wasm32"))]
    bar: Option<UpdateBar>,
    /// The desktop app turns the check at start on; tests and the web build leave it off.
    #[cfg(not(target_arch = "wasm32"))]
    startup_check: bool,
    #[cfg(not(target_arch = "wasm32"))]
    check_requested: bool,
    pub(crate) manual_window_open: bool,
    #[cfg(target_arch = "wasm32")]
    pub(crate) status_message: Option<String>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            updater: Updater::new(&crate::UPDATE_APP, env!("CARGO_PKG_VERSION")).with_source(std::sync::Arc::new(site_check)),
            #[cfg(not(target_arch = "wasm32"))]
            bar: None,
            #[cfg(not(target_arch = "wasm32"))]
            startup_check: false,
            #[cfg(not(target_arch = "wasm32"))]
            check_requested: false,
            manual_window_open: false,
            #[cfg(target_arch = "wasm32")]
            status_message: None,
        }
    }
}

impl EffectwaraqApp {
    /// Whether the app asks for a newer release when it starts (off until the desktop app turns it on).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_startup_update_check(&mut self, on: bool) {
        self.updates_rt.startup_check = on;
    }
}

/// Restart to Update. With unsaved changes the result dialog closes and the window is asked to
/// close, so the unsaved-changes prompt opens. Cancel there leaves the update ready. An open
/// startup prompt keeps its own Restart to Update and save-first note, so the window stays open.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn restart_to_update(rt: &mut Runtime, ctx: &egui::Context, clean: bool) {
    if clean {
        rt.updater.restart_to_update();
        return;
    }
    rt.manual_window_open = false;
    rt.updater.dismiss_status();
    if rt.updater.prompt_open() {
        return;
    }
    // Without a prompt this only takes the close a finished installation queued, so a save after
    // Cancel does not close the app.
    let _ = rt.updater.take_close(true);
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}

pub(crate) fn check(app: &mut EffectwaraqApp) {
    // A Nightly session is replaced by Waraq Hub, never by the stable release feed: a
    // "restart to update" there would install stable over the nightly build.
    if !crate::channel::stable_services_allowed() {
        app.ui.status = "Updates come with the Waraq Hub's Nightly channel.".into();
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        app.updates_rt.check_requested = true;
        app.updates_rt.manual_window_open = true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        app.updates_rt.manual_window_open = true;
        app.updates_rt.status_message = Some(crate::i18n::tr("Update check is not supported in the web browser.").to_string());
    }
}

pub(crate) fn tick(app: &mut EffectwaraqApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt = &mut app.updates_rt;
        // The bar asks in the background, after the first frame.
        if rt.startup_check && rt.bar.is_none() {
            rt.bar = Some(UpdateBar::start(notice_config(), ctx));
        }
        if std::mem::take(&mut rt.check_requested) {
            // With the Hub, the bar reports the check; without it, the dialog does.
            if rt.bar.as_mut().is_some_and(|bar| bar.check_now(ctx)) {
                rt.manual_window_open = false;
            } else {
                rt.updater.check_now();
            }
        }
        rt.updater.tick(ctx);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

/// The "update is ready" bar, above the workspace. "Restart now" saves first; if the project is
/// still unsaved (the save was cancelled, or waits for a file name), the bar stays.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn bar(app: &mut EffectwaraqApp, ui: &mut egui::Ui) {
    let lang = if app.arabic_ui() { Lang::Ar } else { Lang::En };
    let Some(bar) = app.updates_rt.bar.as_mut() else { return };
    if bar.show(ui, lang) != BarAction::Restart || app.dialog.is_some() {
        return;
    }
    let ctx = ui.ctx().clone();
    if app.session.is_dirty()
        && let Err(error) = crate::menus::invoke(app, &ctx, "file.save", serde_json::json!({}))
    {
        app.ui.status = error;
    }
    if app.session.is_dirty() {
        return;
    }
    if let Some(bar) = app.updates_rt.bar.as_mut()
        && waraq_update_notice::hand_to_hub(bar.config())
    {
        bar.hide();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// Whether the check result dialog shows this frame. It answers Help ▸ Check for Updates until the
/// requested check ends, and it shows whenever the status is not idle: at the first start after an
/// update, the check at start leaves `Updated` or `InstallFailed`. A check that finds a release
/// leaves the status idle and the startup prompt takes over, so the dialog closes then.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn result_window_open(open: bool, status: &Status, check_requested: bool) -> bool {
    !matches!(status, Status::Idle) || (open && check_requested)
}

/// One pass of the update flow, before the dialog host runs: answers the result dialog closed in
/// the last pass, drives the update prompt, and keeps the result dialog open and current while it
/// answers Help ▸ Check for Updates or the updater has something to report.
pub(crate) fn show(app: &mut EffectwaraqApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // The restart helper is scheduled before the app closes, so no update starts over unsaved work.
        let clean = !app.session.is_dirty();
        // Answered before the dialog is kept open below, so a dismissed outcome does not open again at once.
        match app.framework_dialogs.take::<UpdateCheckDialog>() {
            Some(DialogResult::Ok(CheckChoice::CheckNow | CheckChoice::CheckAgain)) => app.updates_rt.updater.check_now(),
            Some(DialogResult::Ok(CheckChoice::RestartToUpdate)) => restart_to_update(&mut app.updates_rt, ctx, clean),
            Some(DialogResult::Ok(CheckChoice::Update)) => {
                app.updates_rt.updater.request_install(clean);
            }
            Some(DialogResult::Ok(CheckChoice::Download)) => {
                let cfg = notice_config();
                waraq_update_notice::open_update(&cfg, &waraq_update_notice::update_page(&cfg));
            }
            // Closing the dialog dismisses the outcome it showed.
            Some(_) => {
                app.updates_rt.manual_window_open = false;
                app.updates_rt.updater.dismiss_status();
            }
            None => {}
        }
        match app.updates_rt.updater.run(&mut app.framework_dialogs, clean) {
            Action::OpenUrl(url) => {
                if !waraq_update_notice::open_update(&notice_config(), &url) {
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                }
            }
            Action::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            _ => {}
        }
        let rt = &mut app.updates_rt;
        rt.manual_window_open = result_window_open(rt.manual_window_open, rt.updater.status(), rt.check_requested);
        let shows = rt.manual_window_open;
        let (status, installing, message) = (rt.updater.status().clone(), rt.updater.is_installing(), rt.updater.status_message());
        let dialogs = &mut app.framework_dialogs;
        if shows && !dialogs.is_open::<UpdateCheckDialog>() {
            dialogs.open(UpdateCheckDialog::new(env!("CARGO_PKG_VERSION")));
        } else if !shows && dialogs.is_open::<UpdateCheckDialog>() {
            dialogs.cancel::<UpdateCheckDialog>(ctx);
        }
        if let Some(dialog) = dialogs.get_mut::<UpdateCheckDialog>() {
            dialog.set_status(status);
            dialog.set_installing(installing);
            dialog.set_message(message);
        }
    }

    #[cfg(target_arch = "wasm32")]
    if app.updates_rt.manual_window_open {
        let mut open = true;
        let mut close = false;
        egui::Window::new(crate::i18n::tr("Check for Updates"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                if let Some(msg) = &app.updates_rt.status_message {
                    ui.label(msg);
                }
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(crate::i18n::tr("Close")).clicked() {
                        close = true;
                    }
                });
            });
        if !open || close {
            app.updates_rt.manual_window_open = false;
            app.updates_rt.status_message = None;
        }
    }
}
