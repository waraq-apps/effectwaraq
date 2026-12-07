//! Renders the Arabic interface to PNGs for a person to look at (joined letters, word order,
//! mixed text and digits, lam-alef, diacritics). A separate test binary: turning Arabic on is
//! global to the process.

use effectcraft_engine::Session;
use effectcraft_ui_egui::{Dialog, EffectcraftApp};
use egui_kittest::Harness;
use serde_json::json;

#[test]
fn arabic_interface_renders() {
    let Ok(dir) = std::env::var("ARABIC_SHOTS_DIR") else { return };
    let out = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&out).unwrap();
    effectcraft_ui_egui::enable_arabic();
    let sample = "مؤثرات ورق 2026: لا إله، مَرْحَبًا (EffectWaraq 0.26)";
    let mut s = Session::default();
    s.execute("prefs.set", json!({"key":"general.language","value":"ar"})).unwrap();
    s.execute("comp.new", json!({"name":"تركيب تجريبي 1","width":640,"height":360,"duration":4})).unwrap();
    s.execute("layer.newText", json!({"text":sample,"name":sample})).unwrap();
    std::sync::Arc::make_mut(&mut s.project).settings.gpu_acceleration = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 1000.0))
        .with_context_setup(effectcraft_ui_egui::framework::install_headless)
        .build_eframe(|_| EffectcraftApp::new(s));
    h.run_steps(6);
    h.render().unwrap().save(out.join("workspace.png")).unwrap();
    for (name, dialog) in [("about", Dialog::About), ("new-comp", Dialog::NewComp), ("preferences", Dialog::Settings)] {
        h.state_mut().dialog = Some(dialog);
        h.run_steps(6);
        h.render().unwrap().save(out.join(format!("{name}.png"))).unwrap();
        h.state_mut().dialog = None;
        h.run_steps(2);
    }
}
