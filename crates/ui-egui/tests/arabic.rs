//! Renders the Arabic interface to PNGs for a person to look at (joined letters, word order,
//! mixed text and digits, lam-alef, diacritics), and lists every drawn string that still holds
//! Latin words in `latin.txt`. A separate test binary: turning Arabic on is global to the process.

use std::collections::BTreeSet;
use std::path::Path;

use effectwaraq_engine::Session;
use effectwaraq_ui_egui::{Dialog, EffectwaraqApp};
use egui_kittest::Harness;
use serde_json::{Value, json};

fn holds_latin_word(text: &str) -> bool {
    text.as_bytes().windows(2).any(|w| w[0].is_ascii_alphabetic() && w[1].is_ascii_alphabetic())
}

/// Names that stay in Latin letters in an Arabic interface: makers, models, standards and licences.
const NAMES: [&str; 19] = [
    "MediaPipe Face Landmarker",
    "Face Mesh V2",
    "Segment Anything Model 2",
    "Segment Anything",
    "Hugging Face",
    "Meta AI",
    "Google LLC",
    "Chaoning Zhang et al.",
    "C. Zhang et al.",
    "Nikhila Ravi et al.",
    "SAM 2.1 Tiny",
    "MIT OR Apache-2.0",
    "HDTV 1080",
    "waraqapps.com",
    "Apache-2.0",
    "SHA-256",
    ".ecproj",
    "et al.",
    "model.safetensors",
];
/// Units, formats and product words that are the same in both languages.
const WORDS: [&str; 28] = [
    "px", "ms", "bpc", "fps", "GB", "MB", "Hz", "pt", "sRGB", "VA", "Inter", "Meta", "Microsoft", "Google", "MobileSAM", "SAM", "TinyViT",
    "BlazeFace", "Hiera", "JavaScript", "OpenGL", "wgpu", "WebAssembly", "JSON", "MIT", "CPU", "MediaPipe", "Tiny",
];

/// The line with its English words, when it holds any that no Arabic reader should see.
fn english_words(text: &str) -> Option<String> {
    let mut rest = text.to_string();
    for name in NAMES {
        rest = rest.replace(name, " ");
    }
    // A file name (`mobile_sam.pt`) is not prose.
    let bad: Vec<&str> = rest
        .split_whitespace()
        .filter(|token| !token.contains('_'))
        .flat_map(|token| token.split(|c: char| !c.is_ascii_alphanumeric()))
        .filter(|w| w.len() >= 2 && w.bytes().all(|b| b.is_ascii_alphabetic()) && !WORDS.contains(w))
        .collect();
    (!bad.is_empty()).then(|| format!("{bad:?} in {text}"))
}

fn walk(shape: &egui::Shape, screen: &str, out: &mut BTreeSet<String>) {
    match shape {
        egui::Shape::Vec(shapes) => {
            for s in shapes {
                walk(s, screen, out);
            }
        }
        egui::Shape::Text(t) => {
            let text = t.galley.job.text.as_str();
            if holds_latin_word(text) {
                out.insert(format!("{}\t[{screen}]", text.replace('\n', "\\n")));
            }
        }
        _ => {}
    }
}

/// Settle the screen, save its picture and note what it draws in Latin letters.
fn shot(h: &mut Harness<'_, EffectwaraqApp>, dir: &Path, name: &str, latin: &mut BTreeSet<String>) {
    h.run_steps(6);
    for clipped in &h.output().shapes {
        walk(&clipped.shape, name, latin);
    }
    h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
}

/// Run a menu command; a failure is printed, so one missing screen does not hide the others.
fn invoke(h: &mut Harness<'_, EffectwaraqApp>, id: &str, params: Value) {
    let ctx = h.ctx.clone();
    if let Err(e) = effectwaraq_ui_egui::menus::invoke(h.state_mut(), &ctx, id, params) {
        eprintln!("{id}: {e}");
    }
    h.run_steps(2);
}

#[test]
fn arabic_interface_renders() {
    let Ok(dir) = std::env::var("ARABIC_SHOTS_DIR") else { return };
    let out = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&out).unwrap();
    effectwaraq_ui_egui::enable_arabic();
    let sample = "مؤثرات ورق 2026: لا إله، مَرْحَبًا";
    let mut s = Session::default();
    s.execute("prefs.set", json!({"key":"general.language","value":"ar"})).unwrap();
    s.execute("comp.new", json!({"name":"تركيب تجريبي 1","width":640,"height":360,"duration":4})).unwrap();
    s.execute("layer.newText", json!({"text":sample,"name":sample})).unwrap();
    std::sync::Arc::make_mut(&mut s.project).settings.gpu_acceleration = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 1000.0))
        .with_context_setup(effectwaraq_ui_egui::framework::install_headless)
        .build_eframe(|_| EffectwaraqApp::new(s));
    let mut latin = BTreeSet::new();
    shot(&mut h, &out, "workspace", &mut latin);
    for (name, dialog) in [("about", Dialog::About), ("preferences", Dialog::Settings)] {
        h.state_mut().dialog = Some(dialog);
        shot(&mut h, &out, name, &mut latin);
        h.state_mut().dialog = None;
        h.run_steps(2);
    }

    // Through the command, so the draft is named in the interface language, as a person gets it.
    invoke(&mut h, "app.newComp", json!({}));
    shot(&mut h, &out, "new-comp", &mut latin);
    h.state_mut().dialog = None;
    h.run_steps(2);

    // A solid with an effect: Effect Controls and the Timeline's transform properties.
    h.state_mut().session.execute("layer.newSolid", json!({"name":"طبقة مصمتة","color":"#336699"})).unwrap();
    h.state_mut().session.execute("effect.apply", json!({"effect":"ec.blur.gaussian"})).unwrap();
    invoke(&mut h, "window.panel", json!({"panel":"Effect Controls"}));
    shot(&mut h, &out, "effect-controls", &mut latin);
    invoke(&mut h, "timeline.reveal.position", json!({}));
    for prop in ["anchor", "scale", "rotation", "opacity", "effects"] {
        invoke(&mut h, &format!("timeline.revealAdd.{prop}"), json!({}));
    }
    shot(&mut h, &out, "timeline-transform", &mut latin);

    invoke(&mut h, "app.compSettings", json!({}));
    shot(&mut h, &out, "comp-settings", &mut latin);
    h.state_mut().dialog = None;
    h.run_steps(2);

    for page in [
        "general", "startup", "project", "composition", "previews", "appearance", "grids", "labels", "type", "import", "export",
        "audio", "disk", "memory", "video", "3d", "scripting", "roto", "face", "library",
    ] {
        invoke(&mut h, "app.settings", json!({"page": page}));
        shot(&mut h, &out, &format!("settings-{page}"), &mut latin);
        h.state_mut().dialog = None;
        h.run_steps(2);
    }

    h.state_mut().session.execute("renderQueue.add", json!({})).unwrap();
    invoke(&mut h, "window.panel", json!({"panel":"Render Queue"}));
    shot(&mut h, &out, "render-queue", &mut latin);
    invoke(&mut h, "window.panel", json!({"panel":"Effects & Presets"}));
    shot(&mut h, &out, "effects-presets", &mut latin);

    h.state_mut().ui.start_screen = true;
    shot(&mut h, &out, "home", &mut latin);

    let list: Vec<String> = latin.into_iter().collect();
    std::fs::write(out.join("latin.txt"), list.join("\n")).unwrap();
    let english: Vec<String> = list.iter().filter_map(|line| english_words(line.split('\t').next().unwrap_or(""))).collect();
    assert!(english.is_empty(), "English left in the Arabic interface:\n{}", english.join("\n"));
}
