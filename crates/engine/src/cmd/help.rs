//! Help menu: documentation links, and the Home screen's Waraq links (the frontend opens `Event::OpenUrl`).

use serde_json::{Value, json};

use super::{CommandSpec, always, str_p};
use crate::links;
use crate::{Event, Result, Session, cmd};

fn open(s: &mut Session, url: String) -> Result<Value> {
    s.events.push(Event::OpenUrl(url.clone()));
    Ok(json!({"url": url}))
}

/// One of the other Waraq apps (Home ▸ More Waraq apps), by its English or Arabic name.
fn sibling(s: &mut Session, p: &Value) -> Result<Value> {
    open(s, links::waraq_app_url(str_p(p, "app").unwrap_or("")).into())
}

/// Help ▸ EffectWaraq Help / Scripting Help / Expression Reference / Effect Reference.
fn docs(s: &mut Session, p: &Value) -> Result<Value> {
    let page = match str_p(p, "page").unwrap_or("help") {
        "scripting" => "docs/control-protocol.md",
        // The reader-facing expression reference is not written yet: the closest page is the parity notes.
        "expressions" => "docs/scripting-parity.md",
        "effects" => "docs/effects.md",
        "agents" => "docs/agents.md",
        _ => "README.md",
    };
    open(s, format!("{}/blob/main/{page}", links::GITHUB))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("help.docs", "EffectWaraq Help...", [], Some("F1"), "{page?: help|scripting|expressions|effects|agents}", always, docs),
        cmd!("help.website", "waraqapps.com", [], None, "{}", always, |s, _| open(s, links::WARAQ_SITE.into())),
        cmd!("help.inAppTutorials", "In-App Tutorials...", ["Help"], None, "{} → the Home screen's Learn tab", always, |s, p| super::frontend(
            s,
            "help.inAppTutorials",
            p
        )),
        cmd!("help.sibling", "Other Waraq Apps", [], None, "{app: an English or Arabic name from Home ▸ More Waraq apps}", always, sibling),
    ]
}
