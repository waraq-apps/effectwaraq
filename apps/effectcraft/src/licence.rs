//! The licence lock of the desktop program: every Waraq program locks like PDFWaraq. The plan of each
//! user is set on waraqapps.com; the owner plan never locks. Without a valid licence the program does
//! not start working (no read-only mode: a half-open editor could still change and save a project).

use std::cell::RefCell;

use waraq_licence::ui::{Access, AppName, Gate, Lang};
use waraq_licence::{Config, LockPolicy};

thread_local! {
    static BLOCKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // The window runs on one thread; the gate holds a channel and is not `Sync`.
    static GATE: RefCell<Option<Gate>> = const { RefCell::new(None) };
}

/// Start the gate and its background check. Called once, from the window thread.
pub fn start() {
    let config = Config::new("effect", env!("CARGO_PKG_VERSION")).policy(LockPolicy::Refuse);
    let gate = Gate::start(config, AppName::new("EffectWaraq", "EffectWaraq"));
    GATE.with(|g| *g.borrow_mut() = Some(gate));
    // blocked until the first frame has asked the gate
    BLOCKED.with(|b| b.set(true));
}

/// Draw the gate's screen when the licence does not allow the program; true when it did.
pub fn blocked(ui: &mut egui::Ui, arabic: bool) -> bool {
    let lang = if arabic { Lang::Ar } else { Lang::En };
    let blocked = GATE.with(|g| g.borrow_mut().as_mut().is_some_and(|gate| gate.show(ui, lang) == Access::Blocked));
    BLOCKED.with(|b| b.set(blocked));
    blocked
}

/// Whether the gate blocked the last frame: the program's own work (control commands, imports,
/// menu commands, agents) stands still with it.
pub fn is_blocked() -> bool {
    BLOCKED.with(std::cell::Cell::get)
}

/// The account window (name, plan, end date, sign out).
pub fn open_account() {
    GATE.with(|g| {
        if let Some(gate) = g.borrow_mut().as_mut() {
            gate.open_account();
        }
    });
}
